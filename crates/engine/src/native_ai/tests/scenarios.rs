//! The installed scenarios under `original-units-1`: which it plays, what it takes over of their saves, and that
//! their games run without a gap and replay. Self-skipping without `CIVTOT_HOME`.
use super::*;
use crate::events::EventEngine;
use crate::human::{Command, Decision, HumanSession, Phase, Request};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub(in crate::native_ai) struct Installed {
    pub path: String,
    pub bytes: Vec<u8>,
    pub rules: Rules,
    pub events: Option<EventEngine>,
}

pub(in crate::native_ai) fn installed(path: &str) -> Option<Installed> {
    let home = PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
    let file = home.join(path);
    let bytes = std::fs::read(&file).ok()?;
    let beside = |name: &str| {
        let folder = file.parent()?;
        let entry = std::fs::read_dir(folder).ok()?.flatten().find(|e| {
            let found = e.file_name();
            found.to_string_lossy().eq_ignore_ascii_case(name)
        })?;
        std::fs::read(entry.path())
            .ok()
            .map(|b| tot_kit::latin1(&b))
    };
    let rules = beside("Rules.txt").or_else(|| {
        let own = std::fs::read(Path::new(&home).join("Original/Rules.txt")).ok()?;
        Some(tot_kit::latin1(&own))
    })?;
    let events = beside("Events.txt").and_then(|t| tot_kit::parse_events(&t).ok());
    Some(Installed {
        path: path.into(),
        bytes,
        rules: tot_kit::parse_rules(&rules),
        events: events.map(EventEngine::new),
    })
}

fn start(s: &Installed, human: u8, seed: u64) -> Result<HumanSession, String> {
    let (rules, events) = (s.rules.clone(), s.events.clone());
    let policy = AiPolicy::OriginalUnits1;
    HumanSession::scenario(&s.path, &s.bytes, rules, events, human, policy, seed)
}

/// A person who only answers and ends turns.
fn rest(s: &mut HumanSession, human: u8, turns: i16) {
    visit(s, human, turns, &mut |_, _| None);
}

/// The same, who sends an emissary to whom `whom` says.
fn visit(
    s: &mut HumanSession,
    human: u8,
    turns: i16,
    whom: &mut dyn FnMut(&HumanSession, Option<&Decision>) -> Option<u8>,
) {
    let last = s.view().observation.turn + turns;
    while s.view().observation.turn < last {
        match s.phase() {
            Phase::Opponents => {
                s.advance(256);
                continue;
            }
            Phase::Human => {}
            _ => return,
        }
        let sent = whom(s, s.view().decision.as_ref());
        let command = match s.view().decision {
            Some(Decision::Research { id, available, .. }) => Command::Research {
                decision: id,
                advance: available[0],
            },
            Some(Decision::Emissary { id, .. }) => Command::AnswerEmissary {
                decision: id,
                yes: id % 3 != 0,
            },
            Some(Decision::Ransom { id, .. }) => Command::AnswerRansom {
                decision: id,
                pay: false,
            },
            Some(Decision::Government { id, eligible }) => Command::Government {
                decision: id,
                government: eligible[0],
            },
            Some(Decision::Rates { id, opening, .. }) => Command::ReviewRates {
                decision: id,
                tax: opening[0],
                science: opening[2],
            },
            Some(Decision::Audience { id, choices, .. }) => Command::AnswerAudience {
                decision: id,
                choice: (id * 7 / 3) as usize % choices.len(),
            },
            None => match (s.long_move_question(), sent) {
                (Some(unit), _) => Command::LongMove { unit, go_on: false },
                (None, Some(civ)) => Command::Audience { civ },
                (None, None) => Command::EndTurn,
            },
            other => panic!("{other:?}"),
        };
        let request = Request {
            civ: human,
            revision: s.view().revision,
            id: s.next_request_id().unwrap(),
            command,
        };
        s.submit(request).unwrap();
    }
}

/// The scenarios this policy plays, each with a seat for the person.
const PLAYED: [(&str, u8); 5] = [
    ("FallRome/ROMFALL.scn", 1),
    ("Scenario/Hannibal/Hannibal.scn", 6),
    ("Scenario/Roman Civil Wars/RomCivWars.SCN", 1),
    ("Scenario/ToT_Constantine/Const.scn", 1),
    ("Scenario/ToT_AE-1200BC/ae-1200b.scn", 1),
];

/// Saves of two of them, made in the player's turn.
const SAVED: [(&str, u8); 2] = [
    ("Scenario/FallRome/429dec.sav", 1),
    ("Scenario/Hannibal/Hannibal1.sav", 6),
];

const DEPENDENCIES: &str = "totengine-scenario-dependencies 1\ntest\n";

/// A save as the clients open it: its round goes on.
fn go_on(s: &Installed, human: u8) -> Result<HumanSession, String> {
    let input = crate::human::ScenarioInput {
        path: &s.path,
        snapshot: &s.bytes,
        rules: s.rules.clone(),
        events: s.events.clone(),
    };
    let policy = AiPolicy::OriginalUnits1;
    HumanSession::scenario_initialized_current(input, human, policy, 5, DEPENDENCIES)
}

/// What the probes of the unit loop put into the original's memory for a world, by address.
fn memory(w: &WorldState, rules: &Rules) -> BTreeMap<u32, u8> {
    let mut text = Vec::new();
    land_whole::export_world(&mut text, w, rules);
    visits_live::visit_overlays(&mut text, w, rules);
    let mut memory = BTreeMap::new();
    for line in String::from_utf8(text).unwrap().lines() {
        let (at, bytes) = line.split_once(' ').unwrap();
        let at = u32::from_str_radix(at, 16).unwrap();
        for i in 0..bytes.len() / 2 {
            let byte = u8::from_str_radix(&bytes[2 * i..2 * i + 2], 16).unwrap();
            memory.insert(at + i as u32, byte);
        }
    }
    memory
}

/// Where a civ's record holds what the policy takes over, and how many bytes.
const PLANS: [(u32, u32); 14] = [
    (0x1f, 4),
    (0x50, 8),
    (0x6e, 2),
    (0x72, 2),
    (0x76, 4),
    (0xe0, 80),
    (0x180, 80),
    (0x1d0, 512),
    (0x3d0, 512),
    (0x6d0, 512),
    (0x9d0, 256),
    (0xae0, 16),
    (0xb12, 384),
    (0xc92, 128),
];

/// The civ records of a file and the world begun from it agree in every table of the plans, as the probes
/// name them: the file holds the record from `0x5f68a0 + 3348 * civ` on.
fn holds_the_plans(bytes: &[u8], w: &WorldState, rules: &Rules) -> usize {
    let memory = memory(w, rules);
    let mut told = 0;
    for civ in 0..8u32 {
        for (from, size) in PLANS {
            for at in from..from + size {
                let saved = bytes[tot_kit::OFF_CIV_PROPS + (3348 * civ + at) as usize];
                let here = memory[&(0x5f68a0 + 3348 * civ + at)];
                assert_eq!(here, saved, "civ {civ} byte {at:#x}");
                told += usize::from(saved != 0);
            }
        }
    }
    told
}

/// A file as "Save as scenario" writes it, with the option word `options`.
fn scenario_file(options: u16) -> Vec<u8> {
    let mut bytes = crate::tests_support::synthetic_peace_save(50);
    bytes[660] |= 0xc0;
    let sav = |bytes: &[u8]| tot_kit::parse_sav(bytes).unwrap();
    // The fixture's two units stand off its small map.
    for (unit, x) in sav(&bytes).units.iter().zip([1u8, 5]) {
        let at = bytes
            .windows(unit.raw.len())
            .position(|w| w == unit.raw)
            .unwrap();
        (bytes[at], bytes[at + 2]) = (x, 1);
    }
    // The parameters lie past what the fixture holds.
    while sav(&bytes).ai_state.scenario_flags.is_none() {
        bytes.push(0);
    }
    for at in (0..bytes.len() - 1).rev() {
        let mut marked = bytes.clone();
        marked[at..at + 2].copy_from_slice(&0x5aa5u16.to_le_bytes());
        if tot_kit::parse_sav(&marked).is_ok_and(|s| s.ai_state.scenario_flags == Some(0x5aa5)) {
            bytes[at..at + 2].copy_from_slice(&options.to_le_bytes());
            return bytes;
        }
    }
    panic!("no option word");
}

#[test]
fn a_scenario_begins_with_the_plans_in_its_file_or_says_why_not() {
    let start = |bytes: &[u8], rules: Rules| {
        let policy = AiPolicy::OriginalUnits1;
        HumanSession::scenario("made.scn", bytes, rules, None, 1, policy, 7)
    };
    let blocked = |bytes: &[u8], rules: Rules| start(bytes, rules).err().unwrap_or_default();
    let mut bytes = scenario_file(3);
    let civ = 2;
    let record = tot_kit::OFF_CIV_PROPS + 3348 * civ;
    for (from, size) in PLANS {
        for at in from..from + size {
            bytes[record + at as usize] = (at * 7 + at / 256 + 3) as u8;
        }
    }
    (bytes[record + 0x1e], bytes[record + 0x27]) = (41, 2);
    bytes[record + 0xad2 + 2 * 3] = 77;
    let mut session = start(&bytes, rules()).unwrap();
    session.edit_world_for_tests(|w, rules| {
        assert!(holds_the_plans(&bytes, w, rules) > 2400);
        let ai = w.native_ai.as_ref().unwrap();
        assert_eq!((ai.senate[civ], ai.patience[civ]), (41, 2));
        assert_eq!(ai.passes[civ].liked[3], 77);
        assert_eq!(
            ai.civs,
            1 << civ,
            "the computer civs that live, and no other"
        );
        // It is this turn's civ: its first pass keeps what the file says.
        assert_eq!(ai.tribes[civ], (w.tribe_mark(civ as u8), w.turn));
        // Barbarians on the map are none of its civs.
        let mut raided = w.clone();
        let mut raider = raided.units[1].clone();
        (raider.owner, raider.id) = (0, 99);
        raided.units.push(raider);
        raided.take_over_plans(&bytes, &tot_kit::parse_sav(&bytes).unwrap());
        assert_eq!(raided.native_ai.as_ref().unwrap().civs, 1 << civ);
    });

    // More maps are no reason while nobody lives there.
    let mut maps = tot_kit::parse_sav(&scenario_file(0)).unwrap();
    maps.maps.push(maps.maps[0].clone());
    assert_eq!(crate::native_ai::scenario_blocker(&maps, false), None);
    // Nor are cities there without a unit.
    (maps.cities[0].raw[4], maps.cities[0].raw[86]) = (1, 1);
    assert_eq!(crate::native_ai::scenario_blocker(&maps, false), None);
    maps.units[1].raw[4] = 1;
    let why = crate::native_ai::scenario_blocker(&maps, false).unwrap();
    assert!(why.starts_with("it has 2 maps"), "{why}");
    assert_eq!(crate::native_ai::scenario_blocker(&maps, true), None);
    // The option for a scenario whose civs 1, 3, 6 and 7 have their friends and foes given is no reason.
    let staged = tot_kit::parse_sav(&scenario_file(0x8000)).unwrap();
    assert_eq!(staged.ai_state.scenario_flags, Some(0x8000));
    assert_eq!(crate::native_ai::scenario_blocker(&staged, false), None);
    bytes[660] &= !0x40;
    // A save of a scenario, whose turn this fixture cannot go on with.
    let why = blocked(&bytes, rules());
    assert!(
        why.ends_with("its saved turn cannot go on from this seat"),
        "{why}"
    );
    bytes[660] &= !0x80;
    let why = blocked(&bytes, rules());
    assert!(
        why.ends_with("it is a saved game without a scenario, which nobody has checked"),
        "{why}"
    );
}

/// A scenario whose rules make a move of another number of road steps than three is counted in those steps, as the
/// original does; for the other policies only in a new game that asks for it.
#[test]
fn a_scenario_counts_movement_in_its_road_steps() {
    let bytes = scenario_file(3);
    let with = |steps: u32| {
        tot_kit::parse_rules(&rules_text().replacen(
            "@COSMIC\n3\n",
            &format!("@COSMIC\n{steps}\n"),
            1,
        ))
    };
    let begin = |steps, policy| {
        HumanSession::scenario("made.scn", &bytes, with(steps), None, 1, policy, 7).unwrap()
    };
    let left = |s: &mut HumanSession| {
        let mut left = Vec::new();
        s.edit_world_for_tests(|w, _| left = w.units.iter().map(|u| u.moves_left).collect());
        left
    };
    let thirds = left(&mut begin(3, AiPolicy::OriginalUnits1));
    assert!(thirds.iter().any(|&m| m > 0));
    for steps in [2, 4] {
        let whole: Vec<u32> = thirds.iter().map(|m| m / 3 * steps).collect();
        let mut native = begin(steps, AiPolicy::OriginalUnits1);
        assert_eq!(native.view().observation.movement_parts, steps);
        // It counts so already; it asks for the rest alone, and for the whole talks with its person.
        native.ask_corrections().unwrap();
        assert!(native
            .checkpoint("x")
            .contains(" corrections 20939042848916\n"));
        assert_eq!(left(&mut native), whole);
        // A civ born later gets its player too.
        native.rebirth_for_tests(2);
        assert_eq!(native.unplayed_for_tests(), Vec::<u8>::new());

        assert_eq!(left(&mut begin(steps, AiPolicy::BuiltIn1)), thirds);
        let mut other = begin(steps, AiPolicy::BuiltIn1);
        assert_eq!(other.view().observation.movement_parts, 3);
        other.ask_corrections().unwrap();
        assert_eq!(other.view().observation.movement_parts, steps);
        let text = other.checkpoint("x");
        assert!(text.contains(" corrections 18740019593238\n"));
        let given = Some((bytes.as_slice(), None));
        let again = HumanSession::restore_with(with(steps), "x", &text, given).unwrap();
        assert_eq!((again.view(), again.checkpoint("x")), (other.view(), text));
        // A test's look at the world counts as a change, so it comes last.
        assert_eq!(left(&mut other), whole);
    }
}

/// The units' marks, missions, last steps and refusals come from the file as well.
#[test]
fn a_scenarios_units_keep_what_their_file_says() {
    let bytes = scenario_file(3);
    let sav = tot_kit::parse_sav(&bytes).unwrap();
    // The fixture's unit of civ 2, found by its own record.
    let raw = sav.units[1].raw;
    let at = bytes.windows(raw.len()).position(|w| w == raw).unwrap();
    let mut bytes = bytes;
    bytes[at + 6..at + 8].copy_from_slice(&0x0bffu16.to_le_bytes());
    (bytes[at + 0x0d], bytes[at + 0x0e], bytes[at + 0x10]) = (4, 0x57, 3);
    bytes[at + 0x0b] = 0x48;
    let policy = AiPolicy::OriginalUnits1;
    let mut session =
        HumanSession::scenario("made.scn", &bytes, rules(), None, 1, policy, 7).unwrap();
    session.edit_world_for_tests(|w, _| {
        let memory = w.memory_of(1);
        assert_eq!(memory.flags, 0x38b);
        assert_eq!((memory.step, memory.mission, memory.wait), (4, 0x57, 3));
        assert_eq!(memory.noticed, 0x48);
    });
}

/// Every scenario of the installation this policy plays: its tables are the file's, a turn is played with
/// production chosen, no local missing, and a checkpoint gives the same game and the same text again.
#[test]
fn installed_scenarios_begin_play_and_load() {
    let mut chosen = 0;
    for (path, human) in PLAYED {
        let Some(s) = installed(path) else { return };
        let mut session = start(&s, human, 5).unwrap();
        session.edit_world_for_tests(|w, rules| {
            let told = holds_the_plans(&s.bytes, w, rules);
            assert!(told > 500, "{path}: {told}");
        });
        let mut session = start(&s, human, 5).unwrap();
        rest(&mut session, human, 1);
        let text = session.checkpoint("res");
        assert!(text.contains("original-units-1"));
        let given = Some((s.bytes.as_slice(), s.events.clone()));
        let again = HumanSession::restore_with(s.rules.clone(), "res", &text, given).unwrap();
        assert_eq!(again.view(), session.view(), "{path}");
        assert_eq!(again.checkpoint("res"), text, "{path}");
        session.edit_world_for_tests(|w, _| {
            let t = &w.native_ai.as_ref().unwrap().tally;
            assert!(t.visits > 40, "{path}: {t:?}");
            chosen += t.production_choices;
            assert_eq!(
                (t.missing, t.off_the_map, t.production_refusals),
                (0, 0, 0),
                "{path}"
            );
        });
    }
    assert!(chosen > 50, "{chosen}");
}

/// Every scenario this policy plays can be watched with nobody in it, from the seat its file names, as the clients
/// watch it: each living civ has a player, moves, and nothing is missing.
#[test]
fn installed_scenarios_are_watched() {
    for (path, viewer) in PLAYED {
        let Some(s) = installed(path) else { return };
        let input = crate::human::ScenarioInput {
            path: &s.path,
            snapshot: &s.bytes,
            rules: s.rules.clone(),
            events: s.events.clone(),
        };
        let mut session = HumanSession::watch_scenario(input, viewer, AiPolicy::OriginalUnits1, 5)
            .unwrap_or_else(|why| panic!("{path}: {why}"));
        let mut rounds = 0;
        while rounds < 3 {
            let step = session
                .watch_step()
                .unwrap_or_else(|| panic!("{path}: stands still"));
            rounds += usize::from(step.civ.is_none());
        }
        session.edit_world_for_tests(|w, rules| {
            let t = &w.native_ai.as_ref().unwrap().tally;
            assert!(t.visits > 150, "{path}: {t:?}");
            // Nobody builds the remark that the files' `@UNITS` ends with.
            assert!(s.rules.unit_names().len() >= s.rules.unit_types(), "{path}");
            assert_eq!(rules.unit_names().len(), s.rules.unit_types(), "{path}");
            let last = rules.unit_names().len() as i8;
            assert!(
                w.cities.iter().all(|c| c.city_id == 0 || c.building < last),
                "{path}"
            );
            assert_eq!(
                (t.missing, t.off_the_map, t.production_refusals),
                (0, 0, 0),
                "{path}"
            );
        });
        assert_eq!(session.unplayed_for_tests(), Vec::<u8>::new(), "{path}");
    }
}

/// With nobody's seat in it every civ of the file begins with its plans, the file's player among them; and a start that
/// forgets the plans is refused instead of played without them.
#[test]
fn a_scenario_nobody_plays_takes_over_every_civs_plans() {
    use crate::human::ScenarioStartMode;
    let bytes = scenario_file(3);
    let boot = || {
        let fresh = ScenarioStartMode::FreshTurn;
        let game = Game::scenario_human("made.scn", &bytes, 7, rules(), None, 1, true, fresh);
        game.unwrap().0
    };
    let mut game = boot();
    game.world.human_mask = 0;
    game.take_over_plans(&bytes, false).unwrap();
    assert_eq!(game.world.native_ai.as_ref().unwrap().civs, 0b110);
    holds_the_plans(&bytes, &game.world, &rules());
    assert!(HumanSession::begins_without_plans(boot()));
}

/// A save of a scenario goes on in its round with the plans it holds, saves and loads; from another seat, whose round
/// it is not, it does not begin.
#[test]
fn installed_saves_of_scenarios_go_on_from_their_players_seat() {
    for (path, human) in SAVED {
        let Some(s) = installed(path) else { return };
        let mut session = go_on(&s, human).unwrap();
        session.edit_world_for_tests(|w, rules| {
            assert!(holds_the_plans(&s.bytes, w, rules) > 500, "{path}");
        });
        let mut session = go_on(&s, human).unwrap();
        rest(&mut session, human, 1);
        let text = session.checkpoint(DEPENDENCIES);
        let given = Some((s.bytes.as_slice(), s.events.clone()));
        let again =
            HumanSession::restore_with(s.rules.clone(), DEPENDENCIES, &text, given).unwrap();
        assert_eq!(again.checkpoint(DEPENDENCIES), text, "{path}");
        session.edit_world_for_tests(|w, _| {
            let t = &w.native_ai.as_ref().unwrap().tally;
            assert!(t.visits > 40 && t.missing == 0, "{path}: {t:?}");
        });
        let why = go_on(&s, 2).err().unwrap();
        assert!(why.ends_with(crate::native_ai::RESTARTS), "{why}");
    }
}

#[test]
fn installed_scenarios_that_stay_refused_say_why() {
    for (path, reason) in [
        ("Midgard/Midgard.SCN", "4 maps"),
        ("Scenario/china/Warring States.scn", "2 maps"),
    ] {
        let Some(s) = installed(path) else { return };
        let why = start(&s, 1, 5).err().unwrap();
        assert!(why.contains(reason), "{why}");
    }
}

/// `0x54cc29`: a computer civ's unit does not step onto terrain the rules close, unless its type stands anywhere.
#[test]
fn a_unit_stays_off_terrain_the_rules_close() {
    let closing = |terrain: usize| {
        let text = rules_text();
        let (head, table) = text.split_once("@TERRAIN\n").unwrap();
        let rows = table.lines().enumerate().map(|(i, row)| {
            let mut fields: Vec<String> = row.split(',').map(String::from).collect();
            if i == terrain {
                fields.resize(16, "no".into());
                fields[15] = "yes".into();
            }
            fields.join(",")
        });
        tot_kit::parse_rules(&format!(
            "{head}@TERRAIN\n{}\n",
            rows.collect::<Vec<_>>().join("\n")
        ))
    };
    let mut w = campaign(3, 30).game.world;
    let open = rules();
    let (unit, civ, direction, to) = (0..w.units.len())
        .filter(|&i| {
            w.units[i].id != 0 && open.unit_domain(usize::from(w.units[i].type_id)) == Some(0)
        })
        .find_map(|i| {
            let u = &w.units[i];
            (0..8u8).find_map(|d| {
                let (dx, dy) = crate::movement::NEIGHBOURS[usize::from(d)];
                let to = w.offset_tile(u.x, u.y, dx, dy)?;
                let land = w.map.terrain_at(to.0, to.1)? != crate::movement::OCEAN_TERRAIN;
                let free = !w.units.iter().any(|o| o.id != 0 && (o.x, o.y) == to);
                (land && free && w.city_at(to.0, to.1).is_none()).then_some((i, u.owner, d, to))
            })
        })
        .unwrap();
    w.memory_mut(unit).step = 8;
    w.units[unit].moves_left = 9;
    let from = (w.units[unit].x, w.units[unit].y);
    let terrain = usize::from(w.map.terrain_at(to.0, to.1).unwrap());
    let mut free = w.clone();
    free.take_step(&open, None, civ, unit, direction);
    assert_eq!((free.units[unit].x, free.units[unit].y), to);
    let wait = w.memory_of(unit).wait;
    w.take_step(&closing(terrain), None, civ, unit, direction);
    assert_eq!((w.units[unit].x, w.units[unit].y), from);
    assert_eq!(
        (w.memory_of(unit).wait, w.units[unit].moves_left),
        (wait + 1, 9)
    );
}

/// The person sends emissaries in the installed scenarios as in an ordinary game: every civ in contact has a mood, the
/// talks go on after a save, and the order log alone tells them again.
#[test]
fn emissaries_go_out_in_the_installed_scenarios() {
    let (mut told, mut silent) = (BTreeMap::new(), Vec::new());
    for (path, human) in PLAYED {
        let Some(s) = installed(path) else { return };
        let mut session = start(&s, human, 5).unwrap();
        session.ask_corrections().unwrap();
        let (mut asked, mut saved, mut done) = (0, 0, BTreeMap::new());
        let source = Some((s.bytes.as_slice(), s.events.clone()));
        visit(&mut session, human, 8, &mut |now, decision| {
            let turn = now.view().observation.turn;
            if let Some(Decision::Audience { key, .. }) = decision {
                *told.entry(*key).or_insert(0) += 1;
                asked += 1;
                if asked % 9 == 1 && saved < 3 {
                    saved += 1;
                    let text = now.checkpoint("x");
                    let source = source.clone();
                    let again = HumanSession::restore_with(s.rules.clone(), "x", &text, source);
                    let again = again.unwrap();
                    assert_eq!(again.view().decision, now.view().decision, "{path}");
                    assert_eq!(again.checkpoint("x"), text, "{path}");
                }
            }
            if decision.is_some() {
                return None;
            }
            for civ in now.foreign_report().civs {
                assert!(civ.mood.is_some_and(|mood| mood <= 8), "{path}: {civ:?}");
            }
            let open = (1..8).find(|&c| done.get(&c) != Some(&turn) && now.audience(c).is_ok())?;
            done.insert(open, turn);
            Some(open)
        });
        // The authors of Hannibal and of Constantine let the person address nobody.
        if asked == 0 {
            let met = session.foreign_report().civs;
            let forbidden = Err(crate::human::TALKS_FORBIDDEN);
            silent.push(path);
            assert!(!met.is_empty());
            assert!(met.iter().all(|c| session.audience(c.civ) == forbidden));
            continue;
        }
        assert!(saved > 0, "{path}: {asked}");
        assert!(session.order_log().contains(" audience "), "{path}");
        let (text, source) = (session.checkpoint("x"), source.clone());
        let again = HumanSession::restore_with(s.rules.clone(), "x", &text, source).unwrap();
        assert_eq!(again.checkpoint("x"), text, "{path}");
    }
    assert_eq!(silent, [PLAYED[1].0, PLAYED[3].0]);
    for key in ["DIPLOMACYMENU", "FAVORMENU", "GIFTMENU"] {
        assert!(told.contains_key(key), "{key}: {told:?}");
    }
}

/// In the installed scenarios the civs speak of the person's troops near their cities, and only in games that ask for it. The
/// game is the same after a save with the demand open, and the order log alone tells it.
#[test]
fn troops_near_cities_are_spoken_of_in_the_installed_scenarios() {
    use crate::native_ai::parley::troops::TROOPS;
    let near = ["INTRUDER", "VIOLATOR", "ADMIRECITY", "NEARCITY", "TERMS"];
    let (mut demands, mut warnings) = (0, 0);
    for ((path, human), (peace, but)) in PLAYED
        .into_iter()
        .flat_map(|scenario| [(false, 0), (true, 0), (true, TROOPS)].map(|how| (scenario, how)))
    {
        let Some(mut s) = installed(path) else { return };
        if peace {
            // As if the person had made peace with everybody before it began.
            for other in (1..8usize).filter(|&k| k != usize::from(human)) {
                for (a, b) in [(usize::from(human), other), (other, usize::from(human))] {
                    let at = tot_kit::OFF_CIV_PROPS + 3348 * a + 0x28 + 4 * b;
                    s.bytes[at..at + 4].copy_from_slice(&5u32.to_le_bytes());
                }
            }
        }
        let source = Some((s.bytes.as_slice(), s.events.clone()));
        {
            let mut session = start(&s, human, 5).unwrap();
            session.ask_corrections_but(but).unwrap();
            let (mut told, mut seen, mut saved) = (BTreeMap::new(), 0, false);
            visit(&mut session, human, 10, &mut |now, decision| {
                let v = now.view();
                let new = (v.dispatch_serial - seen) as usize;
                seen = v.dispatch_serial;
                for news in &v.dispatches[v.dispatches.len() - new.min(v.dispatches.len())..] {
                    if let crate::human::Dispatch::Spoke { key, .. } = news {
                        if near.iter().any(|n| key.starts_with(n)) {
                            *told.entry(*key).or_insert(0) += 1;
                        }
                    }
                }
                if let Some(Decision::Emissary {
                    civ, key, about, ..
                }) = decision
                {
                    if key.starts_with("VIOLATOR") {
                        let units = now.troops_in_question(*civ);
                        assert_eq!(units.len(), usize::from(about.units), "{path}");
                        assert!(now.city_named(about.city.unwrap().into()).is_some());
                        *told.entry("asked").or_insert(0) += 1;
                        if !saved {
                            saved = true;
                            let text = now.checkpoint("x");
                            let rules = s.rules.clone();
                            let again =
                                HumanSession::restore_with(rules, "x", &text, source.clone());
                            assert_eq!(again.unwrap().view().decision, v.decision, "{path}");
                        }
                    }
                }
                None
            });
            eprintln!(
                "{path}, ten turns, peace {peace}, correction {}: {told:?}",
                but == 0
            );
            if but != 0 {
                assert!(told.is_empty());
            }
            demands += told.get("asked").copied().unwrap_or(0);
            warnings += told.values().sum::<i32>();
            let text = session.checkpoint("x");
            let again = HumanSession::restore_with(s.rules.clone(), "x", &text, source.clone());
            assert_eq!(again.unwrap().checkpoint("x"), text, "{path}");
        }
    }
    // Most of these begin at war, or with nobody near a friend.
    assert!(warnings >= demands && warnings > 0, "{demands} {warnings}");
}

/// F3 sends nobody to a civ that the scenario's events forbid the person to address (`0x4279fc`).
#[test]
fn a_scenario_may_forbid_an_audience() {
    let bytes = scenario_file(0);
    let begin = |talker: &str, listener: &str| {
        let text = format!(
            "@BEGINEVENTS\n@IF\nNEGOTIATION\ntalker={talker}\ntalkertype=HumanOrComputer\nlistener={listener}\n\
             listenertype=HumanOrComputer\n@THEN\n@ENDIF\n@ENDEVENTS\n"
        );
        let events = EventEngine::new(tot_kit::parse_events(&text).unwrap());
        let policy = AiPolicy::OriginalUnits1;
        let events = Some(events);
        let mut s = HumanSession::scenario("x.scn", &bytes, rules(), events, 1, policy, 5).unwrap();
        s.ask_corrections().unwrap();
        s
    };
    let mut names = Vec::new();
    begin("Nobody", "Nobody").edit_world_for_tests(|w, _| names = w.event_civ_names().to_vec());
    let other = (2..8).find(|&c| begin("Nobody", "Nobody").audience(c).is_ok());
    let other = other.expect("somebody in contact");
    let (me, them) = (&names[1], &names[usize::from(other)]);
    let forbidden = Err(crate::human::TALKS_FORBIDDEN);
    let mut s = begin(me, them);
    assert_eq!(s.audience(other), forbidden);
    let request = Request {
        civ: 1,
        revision: s.view().revision,
        id: s.next_request_id().unwrap(),
        command: Command::Audience { civ: other },
    };
    assert!(s.submit(request).is_err());
    // The direction counts.
    assert_eq!(begin(them, me).audience(other), Ok(()));
}

/// A scenario's NEGOTIATION clauses (`0x4d3450`): two civs that may not talk do not even meet, and a person who
/// may not address a civ has no emissary of it.
#[test]
fn civs_a_scenario_forbids_to_talk_do_not() {
    let rules = rules();
    let mut w = campaign(3, 30).game.world;
    let civs = w.living_civs();
    let (a, b) = (civs[0], civs[1]);
    let name = |c: u8| w.event_civ_names()[usize::from(c)].clone();
    let text = format!(
        "@BEGINEVENTS\n@IF\nNEGOTIATION\ntalker={}\ntalkertype=HumanOrComputer\nlistener={}\n\
         listenertype=HumanOrComputer\n@THEN\n@ENDIF\n@ENDEVENTS\n",
        name(a),
        name(b)
    );
    let events = EventEngine::new(tot_kit::parse_events(&text).unwrap());
    let strangers = |w: &mut WorldState| {
        for (x, y) in [(a, b), (b, a)] {
            w.diplomacy[usize::from(x)][usize::from(y)] = 0;
        }
    };
    strangers(&mut w);
    let mut met = w.clone();
    met.talking(|w, talks| w.talk(&rules, a, b, talks));
    assert_ne!(met.diplomacy[usize::from(a)][usize::from(b)], 0);
    w.look_up_bars(&events);
    let mut barred = w.clone();
    barred.talking(|w, talks| w.talk(&rules, a, b, talks));
    assert_eq!(barred.diplomacy[usize::from(a)][usize::from(b)], 0);
    // `a` is a person: whoever may not be addressed sends no emissary either, though the two have met.
    let window = |w: &WorldState| {
        let mut w = w.clone();
        w.human_mask = 1 << a;
        w.native_ai.as_mut().unwrap().civs &= !(1 << a);
        // The two are at war, so there is something to speak of.
        for (x, y) in [(a, b), (b, a)] {
            w.diplomacy[usize::from(x)][usize::from(y)] = 0x2001;
        }
        w.await_window(a, b);
        let meeting = w.native_ai.as_ref().unwrap().waiting[0];
        let (said, asks, _) = w.open_window(&rules, meeting, &[]);
        assert!(said.is_empty() && !w.talk_is_due());
        (asks.is_some(), w.diplomacy[usize::from(a)][usize::from(b)])
    };
    let (asks, word) = window(&w);
    assert!(
        !asks && word & crate::native_ai::relations::MET != 0,
        "{word:#x}"
    );
    assert!(window(&met).0);
    // The direction counts.
    barred.talking(|w, talks| w.talk(&rules, b, a, talks));
    assert_ne!(barred.diplomacy[usize::from(a)][usize::from(b)], 0);
}

#[test]
#[ignore = "native oracle input export, invoked by tools/ai_visit_scenario_check.py"]
fn export_visits_scenarios() {
    let path = std::env::var("TOTENGINE_VISIT_EXPORT").expect("path to the scratch overlay file");
    let turns = std::env::var("TOTENGINE_LIVE_ROUNDS").map_or(40, |r| r.parse().unwrap());
    // Another number of road steps to a move than the scenario's own.
    let steps = std::env::var("TOTENGINE_ROAD_STEPS").ok();
    std::thread::scope(|scope| {
        for (game, &(file, human)) in (1..).zip(PLAYED.iter().chain(&SAVED)) {
            let (path, steps) = (&path, steps.clone());
            scope.spawn(move || {
                let mut s = installed(file).expect("CIVTOT_HOME with the scenarios");
                if let Some(steps) = steps.filter(|_| !file.ends_with(".sav")) {
                    s.rules.sections.get_mut("COSMIC").unwrap().rows[0][0] = steps;
                }
                let session = match file.ends_with(".sav") {
                    true => go_on(&s, human),
                    false => start(&s, human, 5),
                };
                let mut session = session.unwrap();
                // Of what a new game asks for, only that the original's unit AI orders every land role.
                session
                    .ask_corrections_but(!crate::native_ai::EVERY_LAND_ROLE)
                    .unwrap();
                let kept =
                    visits_live::watched(&s.rules, game, 2, || rest(&mut session, human, turns));
                visits_live::export_game(path, game, &s.rules, kept);
            });
        }
    });
}

/// The wait after End Turn in the scenarios against `builtin-1`, and that forty turns run without a gap.
/// `cargo test --release -p engine --lib native_ai::tests::scenarios::wait -- --ignored --nocapture --test-threads 1`
#[test]
#[ignore = "a measurement, some minutes in a release build"]
fn waits_in_the_scenarios() {
    let turns = std::env::var("TOTENGINE_LIVE_ROUNDS").map_or(40, |r| r.parse().unwrap());
    for (path, human) in PLAYED {
        let Some(s) = installed(path) else { return };
        for policy in [AiPolicy::BuiltIn1, AiPolicy::OriginalUnits1] {
            let (rules, events) = (s.rules.clone(), s.events.clone());
            let mut session =
                HumanSession::scenario(&s.path, &s.bytes, rules, events, human, policy, 5).unwrap();
            // As the clients begin it.
            if session.may_close_terrain() {
                let request = Request {
                    civ: human,
                    revision: session.view().revision,
                    id: session.next_request_id().unwrap(),
                    command: Command::CloseTerrain,
                };
                session.submit(request).unwrap();
            }
            let (mut all, mut longest, mut played) = (0., 0f64, 0);
            while played < turns && session.view().game_over.is_none() {
                let clock = std::time::Instant::now();
                rest(&mut session, human, 1);
                let one = clock.elapsed().as_secs_f64();
                (all, longest, played) = (all + one, longest.max(one), played + 1);
            }
            let mean = all / f64::from(played);
            let mut line = format!(
                "{path} {} {played} turns: mean {mean:.2} s, longest {longest:.2} s",
                policy.id()
            );
            session.edit_world_for_tests(|w, _| {
                if let Some(ai) = w
                    .native_ai
                    .as_ref()
                    .filter(|_| policy == AiPolicy::OriginalUnits1)
                {
                    let t = &ai.tally;
                    line += &format!("; {t:?}");
                    assert_eq!((t.missing, t.off_the_map, t.production_refusals), (0, 0, 0));
                }
            });
            eprintln!("{line}");
        }
    }
}

#[test]
#[ignore = "a look at every save of the installation"]
fn survey_saves() {
    let home = PathBuf::from(std::env::var_os("CIVTOT_HOME").unwrap());
    let mut folders = vec![home.clone()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            if !path
                .extension()
                .is_some_and(|e| e.eq_ignore_ascii_case("sav"))
            {
                continue;
            }
            let name = path
                .strip_prefix(&home)
                .unwrap()
                .to_string_lossy()
                .into_owned();
            let s = installed(&name).unwrap();
            let Ok(sav) = tot_kit::parse_sav(&s.bytes) else {
                continue;
            };
            if !crate::scenario::is_scenario_save(&sav) {
                continue;
            }
            let start = go_on(&s, sav.player_civ);
            let mut line = String::new();
            let end = start.map(|mut session| {
                let first = session.view().observation.turn;
                rest(&mut session, sav.player_civ, 10);
                let turn = session.view().observation.turn;
                let text = session.checkpoint(DEPENDENCIES);
                let given = Some((s.bytes.as_slice(), s.events.clone()));
                let again = HumanSession::restore_with(s.rules.clone(), DEPENDENCIES, &text, given)
                    .unwrap();
                assert_eq!(again.checkpoint(DEPENDENCIES), text);
                session.edit_world_for_tests(|w, _| {
                    line = format!("{:?}", w.native_ai.as_ref().unwrap().tally)
                });
                (first, turn)
            });
            eprintln!(
                "SAVE {name} seat {} turn {}: {end:?} {}",
                sav.player_civ,
                sav.turn,
                &line[..line.len().min(420)]
            );
        }
    }
}
