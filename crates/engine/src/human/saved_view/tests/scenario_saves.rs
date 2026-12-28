//! Saves of a scenario being played (#874).
use super::*;
use crate::scenario::{
    movement_unit, resume_blocker, saved_events_blocker, saved_moves_left, saved_view_blocker,
    start_mode,
};

/// Twenty-one gold to civ 1 each turn, once, and music at every load.
const EVENTS: &str = "@IF\nSCENARIOLOADED\n@THEN\nPLAYCDTRACK\n3\n@ENDIF\n\
    @IF\nTURN\nturn=-1\n@THEN\nJUSTONCE\nCHANGEMONEY\nreceiver=Testers\namount=21\n@ENDIF\n";

/// `snapshot` as a file with these flags and event records `(trigger, action, modifier)`.
fn scenario(flags: u16, records: &[(u32, u32, u32)]) -> Vec<u8> {
    let mut bytes = snapshot();
    bytes[660..662].copy_from_slice(&flags.to_le_bytes());
    bytes.extend([0; 1453 + 60]);
    if flags & 0xc0 != 0 {
        bytes.extend([0; 100]);
    }
    bytes.extend([0; 340]);
    bytes.extend(b"EVNT");
    bytes.extend((records.len() as u32).to_le_bytes());
    for &(trigger, action, modifier) in records {
        let mut record = [0; 276];
        for (at, word) in [(0, trigger), (4, action), (8, modifier)] {
            record[at..at + 4].copy_from_slice(&word.to_le_bytes());
        }
        bytes.extend(record);
    }
    bytes
}

const SPENT: u32 = 0x2000_0000;
const FRESH: [(u32, u32, u32); 2] = [(0x20, 0, 0), (0x4, 0, 0)];

fn file(text: &str) -> tot_kit::EventFile {
    tot_kit::parse_events(text).unwrap()
}

fn engine() -> EventEngine {
    EventEngine::new(file(EVENTS))
}

fn begin(save: &[u8]) -> HumanSession {
    HumanSession::scenario_initialized_current(
        input(save, Some(engine())),
        1,
        AiPolicy::AiV1,
        9,
        DEPS,
    )
    .unwrap()
}

/// Whichever way the original wrote and loaded the file, it goes on where the engine does.
#[test]
fn native_scenario_resume_vectors() {
    let (mut resumed, mut begun) = (0, 0);
    for line in include_str!("../../../../../../docs/evidence/scenario-resume-vectors.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let v: Vec<u16> = line.split(' ').map(|n| n.parse().unwrap()).collect();
        let (in_file, loaded, resumes) = (v[3], v[4], v[5] == 1);
        assert_eq!(crate::loaded_flags(in_file), loaded, "{line}");
        let mut save = snapshot();
        save[660..662].copy_from_slice(&in_file.to_le_bytes());
        let player = v[2] as u8;
        save[680] = player;
        save[687] = 1 << player;
        let sav = tot_kit::parse_sav(&save).unwrap();
        assert_eq!(resume_blocker(&sav, &rules(), player).is_none(), resumes);
        let mode = start_mode(&sav, &rules(), None, player);
        assert_eq!(mode == ScenarioStartMode::SavedRound, resumes, "{line}");
        if resumes {
            resumed += 1;
        } else {
            begun += 1;
        }
    }
    assert!(resumed > 1000 && begun > 500);
}

#[test]
fn a_scenario_save_keeps_its_view_and_what_has_happened() {
    let gold = |s: &HumanSession| s.game.world.treasury[1];
    let mut paid = Vec::new();
    for spent in [0, SPENT] {
        let save = scenario(0x80, &[FRESH[0], (0x4, spent, 0)]);
        let sav = tot_kit::parse_sav(&save).unwrap();
        assert_eq!(sav.events.as_ref().unwrap().len(), 2);
        let events = file(EVENTS);
        assert_eq!(saved_view_blocker(&sav, &rules(), Some(&events), 1), None);
        let mut s = begin(&save);
        assert_eq!(s.initializer().unwrap().mode, ScenarioStartMode::SavedRound);
        // The same view as an ordinary save of the same world.
        let (view, usual) = (
            s.view().observation,
            current(&snapshot()).view().observation,
        );
        assert_eq!(view.seen, usual.seen);
        assert_eq!(view.units, usual.units);
        assert_eq!(view.cities, usual.cities);
        assert_eq!(view.improvements, usual.improvements);
        let before = gold(&s);
        s.game.close_turn();
        paid.push(gold(&s) - before);
    }
    assert_eq!(paid[0] - paid[1], 21, "a one-time event happens once");
}

/// Checkpoints of builds that began such a save with a fresh turn go on as they were.
#[test]
fn an_older_checkpoint_of_a_scenario_save_restores() {
    let save = scenario(0x80, &FRESH);
    let old = HumanSession::scenario_initialized_as(
        input(&save, Some(engine())),
        1,
        AiPolicy::AiV1,
        9,
        DEPS,
        ScenarioKnowledgeRecipe::EngineSightV1,
        true,
        false,
    )
    .unwrap();
    assert_eq!(
        old.initializer().unwrap().mode,
        ScenarioStartMode::FreshTurn
    );
    let text = old.checkpoint(DEPS);
    let back =
        |text: &str| HumanSession::restore_with(rules(), DEPS, text, Some((&save, Some(engine()))));
    assert_eq!(back(&text).unwrap().checkpoint(DEPS), text);
    let new = begin(&save).checkpoint(DEPS);
    assert_ne!(new, text);
    assert_eq!(back(&new).unwrap().checkpoint(DEPS), new);
    // The entry without an initializer keeps the older start: its checkpoints do not say which.
    // The save's unit has spent a third of its move; only a resumed turn knows that.
    let mut save = snapshot();
    save[660] = 0x80;
    let plain =
        HumanSession::scenario("test.sav", &save, rules(), None, 1, AiPolicy::AiV1, 9).unwrap();
    let left = |s: &HumanSession| s.game.world.units[0].moves_left;
    assert_eq!([left(&plain), left(&old), left(&begin(&save))], [3, 3, 2]);
    let text = plain.checkpoint(DEPS);
    assert_eq!(
        HumanSession::restore_with(rules(), DEPS, &text, Some((&save, None)))
            .unwrap()
            .checkpoint(DEPS),
        text
    );
}

#[test]
fn what_a_save_of_events_cannot_give_is_named() {
    let told = |flags, records: &[(u32, u32, u32)], text: &str| {
        let sav = tot_kit::parse_sav(&scenario(flags, records)).unwrap();
        saved_events_blocker(&sav, Some(&file(text))).unwrap_or_default()
    };
    assert_eq!(told(0x80, &FRESH, EVENTS), "");
    let count = told(0x80, &FRESH[..1], EVENTS);
    assert!(count.contains("1 events of its own") && count.contains("file 2"));
    assert!(told(0x80, &[FRESH[1], FRESH[0]], EVENTS).contains("differ"));
    assert!(told(0x80, &[(0, 0, 0), FRESH[1]], EVENTS).contains("@INITFLAG"));
    let delayed = EVENTS.replace("JUSTONCE\n", "DELAY\ndelay=2\n");
    assert!(told(0x80, &FRESH, &delayed).contains("DELAY"));
    let both = "@IF\nTURN\nturn=2\n@AND\nRANDOMTURN\ndenominator=2\n@THEN\nJUSTONCE\n@ENDIF\n";
    assert!(told(0x80, &[FRESH[1], (0x40, 0, 0)], both).contains("@AND"));
    // Such a save begins a fresh turn, without the saved view.
    let save = scenario(0x80, &FRESH[..1]);
    let fresh = begin(&save);
    let initializer = fresh.initializer().unwrap();
    assert_eq!(initializer.mode, ScenarioStartMode::FreshTurn);
    assert_eq!(
        initializer.knowledge_recipe,
        ScenarioKnowledgeRecipe::EngineSightV1
    );
    let sav = tot_kit::parse_sav(&save).unwrap();
    let reason = saved_view_blocker(&sav, &rules(), Some(&file(EVENTS)), 1).unwrap();
    assert!(reason.contains("events of its own"), "{reason}");
    // Ordinary saves keep the older rule, and so does a scenario's save without a block.
    assert_eq!(told(0, &FRESH[..1], EVENTS), "");
    let mut bare = scenario(0x80, &[]);
    bare.truncate(bare.len() - 8);
    let bare = tot_kit::parse_sav(&bare).unwrap();
    assert_eq!(bare.events, None);
    assert_eq!(saved_events_blocker(&bare, Some(&file(EVENTS))), None);

    // A scenario file, whoever plays; ToTPP's extended format.
    let mut sav = tot_kit::parse_sav(&scenario(0xd0, &[])).unwrap();
    let reason = resume_blocker(&sav, &rules(), 1).unwrap();
    assert!(reason.contains("scenario file begins"), "{reason}");
    sav.research_settings.flags = 0x80;
    assert_eq!(resume_blocker(&sav, &rules(), 1), None);
    sav.version = 0x33;
    let reason = resume_blocker(&sav, &rules(), 1).unwrap();
    assert!(reason.contains("extended format"), "{reason}");
}

/// Startup events that a player sees or that change the world keep the older view recipe; music
/// does not.
#[test]
fn only_a_silent_startup_keeps_the_saved_view() {
    let sav = tot_kit::parse_sav(&scenario(0x80, &FRESH)).unwrap();
    let view = |text: &str| saved_view_blocker(&sav, &rules(), Some(&file(text)), 1);
    assert_eq!(view(EVENTS), None);
    let money = EVENTS.replace("PLAYCDTRACK\n3", "CHANGEMONEY\nreceiver=Testers\namount=1");
    assert!(view(&money).unwrap().contains("startup events"));
}

/// The parts of a movement: 15 in Fall of Rome, 3 without ToTPP's rows.
#[test]
fn spent_movement_counts_in_the_rules_own_parts() {
    let with = |rows: &str| tot_kit::parse_rules(&format!("@COSMIC2\n{rows}\n"));
    assert_eq!(movement_unit(&rules()), 3);
    let rome = "RoadMultiplier, 1,3\nRailroadMultiplier, 1,5\nRiverMultiplier,1, 3";
    assert_eq!(movement_unit(&with(rome)), 15);
    assert_eq!(movement_unit(&with("EventHeapSize, 106480, 7")), 3);
    assert_eq!(movement_unit(&with("RoadMultiplier, 1, 0")), 3);
    // Thirds as before: an overdrawn unit clamps.
    let thirds: Vec<u32> = [0, 1, 3, 5, 6, 250]
        .iter()
        .map(|&b| saved_moves_left(6, b, 3))
        .collect();
    assert_eq!(thirds, [6, 5, 3, 1, 0, 0]);
    // Two moves in fifteenths: a road step, a move, a fifth, all but one part, everything.
    let fifteenths: Vec<u32> = [0, 5, 15, 3, 29, 30]
        .iter()
        .map(|&b| saved_moves_left(6, b, 15))
        .collect();
    assert_eq!(fifteenths, [6, 5, 3, 5, 1, 0]);
}
