//! One order on the opening of a Fall of Rome save, replayed by another process (#874, #882), and
//! the barbarians' ransom left open, answered by another process (#876).
//! The save is the installed `429dec.sav`; `TOTENGINE_WEST_ROMAN_SAVE` names another one, with
//! its scenario's `Rules.txt` and `Events.txt` beside it. Self-skips without either.
use engine::campaign::AiPolicy;
use engine::events::EventEngine;
use engine::human::{
    Command, Decision, HumanSession, Phase, Request, ScenarioInput, ScenarioStartMode,
};
use engine::saved_knowledge::SavedMapKnowledge;
use std::path::{Path, PathBuf};

const DEPS: &str = "totengine-scenario-dependencies 1\ntest\n";
const WEST_ROMANS: u8 = 1;
/// Set for the second process: the directory with the first one's checkpoints.
const REPLAY: &str = "TOTENGINE_REPLAY_DIR";

fn save_path() -> Option<PathBuf> {
    if let Some(own) = std::env::var_os("TOTENGINE_WEST_ROMAN_SAVE") {
        return Some(own.into());
    }
    let home = PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
    let file = home.join("Scenario/FallRome/429dec.sav");
    file.exists().then_some(file)
}

fn beside(file: &Path, wanted: &str) -> String {
    let entry = std::fs::read_dir(file.parent().unwrap())
        .unwrap()
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(wanted))
        .unwrap_or_else(|| panic!("no {wanted} beside the save"));
    tot_kit::latin1(&std::fs::read(entry.path()).unwrap())
}

fn send(s: &mut HumanSession, command: Command) -> Result<(), &'static str> {
    let (id, revision) = (s.next_request_id()?, s.view().revision);
    let request = Request {
        civ: WEST_ROMANS,
        revision,
        id,
        command,
    };
    s.submit(request).map(|_| ())
}

/// The first unit that can still move takes the first step the engine accepts.
fn one_step(s: &mut HumanSession) {
    let v = s.view();
    for &unit in &v.units {
        let at = |s: &HumanSession| {
            let units = s.view().observation.units;
            let u = units.iter().find(|u| u.index == unit.slot)?;
            Some((u.x, u.y, u.moves_left))
        };
        let Some((x, y, left)) = at(s).filter(|u| u.2 > 0) else {
            continue;
        };
        for (dx, dy) in [
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
            (2, 0),
            (-2, 0),
            (0, 2),
            (0, -2),
        ] {
            let to = (x.wrapping_add_signed(dx), y.wrapping_add_signed(dy));
            // A step, not an attack.
            let o = &v.observation;
            if o.units.iter().any(|u| (u.x, u.y) == to) || o.cities.iter().any(|c| (c.x, c.y) == to)
            {
                continue;
            }
            if send(s, Command::Move { unit, to }).is_ok() {
                let (x, y, now) = at(s).expect("the unit is still there");
                assert_eq!((x, y), to);
                assert!(now < left);
                return;
            }
        }
    }
    panic!("no unit could move");
}

fn end_the_turn(s: &mut HumanSession) {
    send(s, Command::EndTurn).unwrap();
    while s.phase() == Phase::Opponents {
        assert!(s.advance(10_000) > 0);
    }
    assert_eq!(s.phase(), Phase::Human);
}

#[test]
fn an_order_on_a_west_roman_save_replays_in_a_fresh_process() {
    let Some(path) = save_path() else { return };
    let bytes = std::fs::read(&path).unwrap();
    let rules = tot_kit::parse_rules(&beside(&path, "Rules.txt"));
    let events = || EventEngine::new(tot_kit::parse_events(&beside(&path, "Events.txt")).unwrap());

    if let Some(dir) = std::env::var_os(REPLAY).map(PathBuf::from) {
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
        let moved = read("moved");
        let restore = |text: &str| {
            HumanSession::restore_with(rules.clone(), DEPS, text, Some((&bytes, Some(events()))))
                .unwrap()
        };
        let mut s = restore(&moved);
        assert_eq!(s.checkpoint(DEPS), moved);
        assert!(format!("{:?}", s.view()) == read("moved-view"), "view");
        end_the_turn(&mut s);
        assert!(s.checkpoint(DEPS) == read("next"), "played on");
        assert!(format!("{:?}", s.view()) == read("next-view"), "next view");
        assert!(restore(&read("next")).view() == s.view(), "restored");
        std::fs::write(dir.join("replayed"), std::process::id().to_string()).unwrap();
        return;
    }

    let saved = tot_kit::parse_sav(&bytes).unwrap();
    assert_eq!((saved.turn, saved.player_civ), (0, WEST_ROMANS));
    assert_eq!(saved.research_settings.flags & 0xc0, 0x80);
    let input = ScenarioInput {
        path: "west-roman-opening.sav",
        snapshot: &bytes,
        rules: rules.clone(),
        events: Some(events()),
    };
    let mut s =
        HumanSession::scenario_initialized_current(input, WEST_ROMANS, AiPolicy::BuiltIn1, 7, DEPS)
            .unwrap();
    // The opening is the save's: resumed, its date, its map, its units.
    assert_eq!(s.initializer().unwrap().mode, ScenarioStartMode::SavedRound);
    let v = s.view();
    assert_eq!((v.phase, v.observation.turn), (Phase::Human, 0));
    assert_eq!(v.observation.date.unwrap().0, 5159);
    let known = SavedMapKnowledge::read(&saved, WEST_ROMANS).unwrap();
    let has = |t: &[bool]| t.iter().filter(|t| **t).count();
    let seen: Vec<_> = v.observation.seen.iter().map(Option::is_some).collect();
    let kept: Vec<_> = known.tiles.iter().map(Option::is_some).collect();
    assert_eq!(seen, kept);
    assert_eq!(v.observation.units.len(), known.units.len());
    assert_eq!(v.observation.cities.len(), known.cities.len());
    let own = |u: &&engine::player::UnitView| u.owner == WEST_ROMANS;
    let spent = |full: bool| {
        let units = v.observation.units.iter().filter(own);
        units
            .filter(|u| (saved.units[u.index].moves_spent() == 0) == full)
            .count()
    };
    eprintln!(
        "opening: {} tiles, {} units, {} cities known; own units {} fresh, {} with movement spent; {} gold",
        has(&seen), v.observation.units.len(), v.observation.cities.len(),
        spent(true), spent(false), v.observation.treasury
    );

    let dir = std::env::temp_dir().join(format!("tot-replay-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let keep = |s: &HumanSession, name: &str| {
        std::fs::write(dir.join(name), s.checkpoint(DEPS)).unwrap();
        std::fs::write(dir.join(format!("{name}-view")), format!("{:?}", s.view())).unwrap();
    };
    one_step(&mut s);
    keep(&s, "moved");
    end_the_turn(&mut s);
    keep(&s, "next");

    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "an_order_on_a_west_roman_save_replays_in_a_fresh_process",
        ])
        .env(REPLAY, &dir)
        .output()
        .unwrap();
    let ran = std::fs::read_to_string(dir.join("replayed"));
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        child.status.success(),
        "{}",
        String::from_utf8_lossy(&child.stdout)
    );
    assert_ne!(ran.unwrap(), std::process::id().to_string());
}

/// Restore a checkpoint of this save.
fn restored(path: &Path, text: &str) -> HumanSession {
    let rules = tot_kit::parse_rules(&beside(path, "Rules.txt"));
    let events = EventEngine::new(tot_kit::parse_events(&beside(path, "Events.txt")).unwrap());
    let bytes = std::fs::read(path).unwrap();
    HumanSession::restore_with(rules, DEPS, text, Some((&bytes, Some(events)))).unwrap()
}

/// On to the next question of the barbarians, or to the person's own turn.
fn play_on(s: &mut HumanSession) -> Option<(u64, String, i32)> {
    while s.phase() == Phase::Opponents {
        assert!(s.advance(10_000) > 0);
    }
    let v = s.view();
    let Some(Decision::Ransom { id, city, gold }) = v.decision else {
        return None;
    };
    let named = v.observation.cities.iter().find(|c| c.index == city.slot);
    Some((id, named.unwrap().name.clone(), gold))
}

fn answer(s: &mut HumanSession, decision: u64, pay: bool) {
    send(s, Command::AnswerRansom { decision, pay }).unwrap();
}

#[test]
fn an_open_ransom_is_answered_in_a_fresh_process() {
    let Some(path) = save_path() else { return };
    if let Some(dir) = std::env::var_os(REPLAY).map(PathBuf::from) {
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
        for pay in [true, false] {
            let mut s = restored(&path, &read("open"));
            assert!(s.checkpoint(DEPS) == read("open"));
            assert!(format!("{:?}", s.view()) == read("open-view"));
            let (id, _, _) = play_on(&mut s).expect("the question is still open");
            answer(&mut s, id, pay);
            while let Some((id, _, _)) = play_on(&mut s) {
                answer(&mut s, id, false);
            }
            assert!(s.checkpoint(DEPS) == read(&format!("{pay}")), "pay: {pay}");
            assert!(format!("{:?}", s.view()) == read(&format!("{pay}-view")));
        }
        std::fs::write(dir.join("replayed"), std::process::id().to_string()).unwrap();
        return;
    }
    let bytes = std::fs::read(&path).unwrap();
    let input = ScenarioInput {
        path: "west-roman-opening.sav",
        snapshot: &bytes,
        rules: tot_kit::parse_rules(&beside(&path, "Rules.txt")),
        events: Some(EventEngine::new(
            tot_kit::parse_events(&beside(&path, "Events.txt")).unwrap(),
        )),
    };
    let mut s =
        HumanSession::scenario_initialized_current(input, WEST_ROMANS, AiPolicy::BuiltIn1, 7, DEPS)
            .unwrap();
    let before = s.view().observation.treasury;
    send(&mut s, Command::WakeBarbarians).unwrap();
    send(&mut s, Command::EndTurn).unwrap();
    let (id, city, gold) = play_on(&mut s).expect("the barbarians ask");
    let purse = s.view().observation.treasury;
    eprintln!("{gold} gold for {city}; {before} at the end of turn, {purse} when asked");
    assert!(purse >= gold);

    let dir = std::env::temp_dir().join(format!("tot-ransom-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let keep = |s: &HumanSession, name: &str| {
        std::fs::write(dir.join(name), s.checkpoint(DEPS)).unwrap();
        std::fs::write(dir.join(format!("{name}-view")), format!("{:?}", s.view())).unwrap();
    };
    keep(&s, "open");
    let open = s.checkpoint(DEPS);
    let mut first = Some(s);
    for pay in [true, false] {
        // The first answer goes on in the session that was never closed.
        let mut s = first.take().unwrap_or_else(|| restored(&path, &open));
        let mine = |s: &HumanSession| {
            let c = s.view().observation.cities;
            c.iter().any(|c| c.name == city && c.owner == WEST_ROMANS)
        };
        answer(&mut s, id, pay);
        assert_eq!(mine(&s), pay);
        if pay {
            assert_eq!(s.view().observation.treasury, purse - gold);
        }
        while let Some((id, next, gold)) = play_on(&mut s) {
            eprintln!("  pay {pay}: then {gold} for {next}");
            answer(&mut s, id, false);
        }
        let o = s.view().observation;
        let own = o.cities.iter().filter(|c| c.owner == WEST_ROMANS).count();
        eprintln!(
            "  pay {pay}: turn {}, {own} cities, {} gold",
            o.turn, o.treasury
        );
        keep(&s, &format!("{pay}"));
    }

    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "an_open_ransom_is_answered_in_a_fresh_process"])
        .env(REPLAY, &dir)
        .output()
        .unwrap();
    let ran = std::fs::read_to_string(dir.join("replayed"));
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        child.status.success(),
        "{}",
        String::from_utf8_lossy(&child.stdout)
    );
    assert_ne!(ran.unwrap(), std::process::id().to_string());
}
