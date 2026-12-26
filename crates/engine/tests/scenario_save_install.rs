//! Resuming a save of a scenario being played (#874) against the installed files: which are
//! admitted and why the others are not, and that the player's view and movement are the save's.
//! Self-skips without `CIVTOT_HOME`.
use engine::campaign::AiPolicy;
use engine::events::EventEngine;
use engine::human::{
    Command, HumanSession, Phase, Request, ScenarioInput, ScenarioKnowledgeRecipe,
    ScenarioStartMode,
};
use engine::saved_knowledge::SavedMapKnowledge;
use engine::scenario::{resume_blocker, saved_events_blocker, saved_view_blocker};
use std::path::{Path, PathBuf};

const DEPS: &str = "totengine-scenario-dependencies 1\ntest\n";

struct Inputs {
    path: String,
    bytes: Vec<u8>,
    sav: tot_kit::SaveFile,
    rules: tot_kit::Rules,
    events: Option<tot_kit::EventFile>,
}

fn inputs(name: &str) -> Option<Inputs> {
    let home = PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
    let file = home.join(name);
    let bytes = std::fs::read(&file).ok()?;
    let beside = |wanted: &str| {
        let dir: &Path = file.parent()?;
        let entry = std::fs::read_dir(dir)
            .ok()?
            .flatten()
            .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(wanted))?;
        Some(tot_kit::latin1(&std::fs::read(entry.path()).ok()?))
    };
    Some(Inputs {
        path: name.into(),
        sav: tot_kit::parse_sav(&bytes).unwrap(),
        bytes,
        rules: tot_kit::parse_rules(&beside("Rules.txt")?),
        events: beside("Events.txt").and_then(|t| tot_kit::parse_events(&t).ok()),
    })
}

impl Inputs {
    fn blocker(&self) -> Option<String> {
        resume_blocker(&self.sav, &self.rules, self.sav.player_civ)
            .or_else(|| saved_events_blocker(&self.sav, self.events.as_ref()))
    }

    fn scenario(&self) -> ScenarioInput<'_> {
        ScenarioInput {
            path: &self.path,
            snapshot: &self.bytes,
            rules: self.rules.clone(),
            events: self.events.clone().map(EventEngine::new),
        }
    }

    fn start(&self) -> HumanSession {
        HumanSession::scenario_initialized_current(
            self.scenario(),
            self.sav.player_civ,
            AiPolicy::BuiltIn1,
            7,
            DEPS,
        )
        .unwrap()
    }
}

/// A request with the next free number.
fn send(s: &mut HumanSession, civ: u8, command: Command) {
    let id = s.next_request_id().unwrap();
    let revision = s.view().revision;
    s.submit(Request {
        civ,
        revision,
        id,
        command,
    })
    .unwrap();
}

/// Every installed save of a scenario: resumed, or the reason why not.
#[test]
fn installed_scenario_saves_resume_or_say_why_not() {
    let resumes = [
        "ORACLE1.SAV",
        "Scenario/FallRome/429dec.sav",
        "Scenario/FallRome/810001.sav",
        "Scenario/FallRome/EDITEST.SAV",
        "Scenario/FallRome/EDITEST2.SAV",
        "Scenario/FallRome/T4PAIR_A.SAV",
        "Scenario/FallRome/T4PAIR_B.SAV",
        "Scenario/FallRome/Va_Auto.SAV",
        "Scenario/Hannibal/Hannibal1.sav",
    ];
    // ORACLE1.SAV lies apart from its scenario, whose events it carries.
    for name in &resumes[1..] {
        let Some(i) = inputs(name) else { return };
        assert_eq!(i.blocker(), None, "{name}");
    }
    let refused = [
        ("ORACLE1.SAV", "64 events of its own"),
        ("FallRome/ROMFALL.scn", "scenario file begins a new game"),
        ("Midgard/Midgard.SCN", "scenario file begins a new game"),
        ("Midgard/Oc_Auto.SAV", "@INITFLAG"),
        ("Scenario/Hannibal/Ha_Auto.SAV", "@INITFLAG"),
        ("Scenario/ToT_AE-1200BC/Ag_Auto.SAV", "road multiplier"),
        ("Scenario/china/deiYan.sav", "extended format"),
    ];
    for (name, reason) in refused {
        let Some(i) = inputs(name) else { return };
        let told = i.blocker().unwrap_or_default();
        assert!(told.contains(reason), "{name}: {told}");
        assert_eq!(
            i.start().initializer().unwrap().mode,
            ScenarioStartMode::FreshTurn
        );
    }
    // The save's player only.
    let i = inputs(resumes[1]).unwrap();
    assert!(resume_blocker(&i.sav, &i.rules, 3).is_some());
}

/// The West Romans' view after loading is what their save holds: tiles, units, cities, and the
/// movement each unit has left, in ToTPP's fifteenths.
#[test]
fn a_west_roman_save_opens_with_its_own_view() {
    for (name, spent) in [
        ("Scenario/FallRome/429dec.sav", 130),
        ("Scenario/FallRome/Va_Auto.SAV", 0),
    ] {
        let Some(i) = inputs(name) else { return };
        assert_eq!(
            saved_view_blocker(&i.sav, &i.rules, i.events.as_ref(), 1),
            None
        );
        let mut s = i.start();
        let initializer = s.initializer().unwrap();
        assert_eq!(initializer.mode, ScenarioStartMode::SavedRound);
        assert_eq!(
            initializer.knowledge_recipe,
            ScenarioKnowledgeRecipe::SavedInitialThenEngineV1
        );
        let v = s.view();
        assert_eq!((v.phase, v.revision), (Phase::Human, 0));
        assert_eq!(v.observation.turn, i.sav.turn);
        let saved = SavedMapKnowledge::read(&i.sav, 1).unwrap();
        let tiles = |t: &[bool]| t.iter().filter(|t| **t).count();
        let seen: Vec<bool> = v.observation.seen.iter().map(Option::is_some).collect();
        let kept: Vec<bool> = saved.tiles.iter().map(Option::is_some).collect();
        assert_eq!(seen, kept);
        assert!(tiles(&seen) > 3000);
        let units: Vec<_> = v
            .observation
            .units
            .iter()
            .map(|u| (u.index, u.owner, u.x, u.y))
            .collect();
        let own: Vec<_> = saved
            .units
            .iter()
            .map(|u| (u.slot, u.owner, u.x, u.y))
            .collect();
        assert_eq!(units, own);
        let cities: Vec<_> = v
            .observation
            .cities
            .iter()
            .map(|c| (c.index, c.owner, c.size))
            .collect();
        let own: Vec<_> = saved
            .cities
            .iter()
            .map(|c| (c.slot, c.owner, u16::from(c.size)))
            .collect();
        assert_eq!(cities, own);
        // Movement: a spent byte of 15 is a whole move.
        let world = engine::boot(&i.sav, 0);
        let mut less = 0;
        for u in v.observation.units.iter().filter(|u| u.owner == 1) {
            let r = &i.sav.units[u.index];
            let full = world.movement_allowance(&i.rules, usize::from(u.type_id), 1, r.damage());
            let left = (full * 5).saturating_sub(u32::from(r.moves_spent()));
            assert_eq!(
                u.moves_left,
                (left / 5).max(u32::from(left > 0)),
                "unit {}",
                u.index
            );
            less += usize::from(u.moves_left < full);
        }
        assert_eq!(less, spent, "{name}");

        // It plays on, some way into the other civilizations' moves, and its checkpoint replays.
        send(&mut s, 1, Command::EndTurn);
        assert_eq!(s.phase(), Phase::Opponents);
        s.advance(24);
        let text = s.checkpoint(DEPS);
        let events = i.events.clone().map(EventEngine::new);
        let back =
            HumanSession::restore_with(i.rules.clone(), DEPS, &text, Some((&i.bytes, events)))
                .unwrap();
        assert_eq!(back.checkpoint(DEPS), text);
        assert_eq!(back.view(), s.view());
    }
}
