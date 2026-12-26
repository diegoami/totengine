//! The barbarians' ransom from a save of the running original (#876, #882): the West Romans of the
//! installed `429dec.sav` end their turn without an order. The question is saved while it is open,
//! and both answers play on alike here and in another process that restores it.
//! Self-skips without `CIVTOT_HOME`.
use engine::campaign::AiPolicy;
use engine::events::EventEngine;
use engine::human::{Command, Decision, HumanSession, Phase, Request, ScenarioInput};
use std::path::{Path, PathBuf};

const DEPS: &str = "totengine-scenario-dependencies 1\ntest\n";
const WEST_ROMANS: u8 = 1;
const REPLAY: &str = "TOTENGINE_RANSOM_DIR";

struct Scenario {
    save: Vec<u8>,
    rules: tot_kit::Rules,
    events: tot_kit::EventFile,
}

impl Scenario {
    fn read() -> Option<Self> {
        let home = PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
        let dir = home.join("Scenario/FallRome");
        let text = |name: &str| Some(tot_kit::latin1(&std::fs::read(dir.join(name)).ok()?));
        Some(Self {
            save: std::fs::read(dir.join("429dec.sav")).ok()?,
            rules: tot_kit::parse_rules(&text("Rules.txt")?),
            events: tot_kit::parse_events(&text("Events.txt")?).ok()?,
        })
    }

    fn events(&self) -> Option<EventEngine> {
        Some(EventEngine::new(self.events.clone()))
    }

    /// The barbarians are woken and the turn is ended, with no order to any unit.
    fn first_question(&self) -> HumanSession {
        let input = ScenarioInput {
            path: "Scenario/FallRome/429dec.sav",
            snapshot: &self.save,
            rules: self.rules.clone(),
            events: self.events(),
        };
        let mut s = HumanSession::scenario_initialized_current(
            input,
            WEST_ROMANS,
            AiPolicy::BuiltIn1,
            7,
            DEPS,
        )
        .unwrap();
        send(&mut s, Command::WakeBarbarians);
        send(&mut s, Command::EndTurn);
        while s.phase() == Phase::Opponents {
            s.advance(256);
        }
        s
    }

    fn restore(&self, text: &str) -> HumanSession {
        let scenario = Some((&self.save[..], self.events()));
        HumanSession::restore_with(self.rules.clone(), DEPS, text, scenario).unwrap()
    }
}

fn send(s: &mut HumanSession, command: Command) {
    let (id, revision) = (s.next_request_id().unwrap(), s.view().revision);
    s.submit(Request {
        civ: WEST_ROMANS,
        revision,
        id,
        command,
    })
    .unwrap();
}

/// Every ransom is answered alike until the West Romans' own turn. What was asked: the city, the
/// gold, and the treasury before.
fn play_on(s: &mut HumanSession, pay: bool) -> Vec<(String, i32, i32)> {
    let mut asked = Vec::new();
    loop {
        let v = s.view();
        match v.decision {
            Some(Decision::Ransom { id, city, gold }) => {
                let slot = |c: &&engine::player::CityView| c.index == city.slot;
                let name = v.observation.cities.iter().find(slot).unwrap().name.clone();
                let before = v.observation.treasury;
                asked.push((name, gold, before));
                send(s, Command::AnswerRansom { decision: id, pay });
                if pay {
                    assert_eq!(s.view().observation.treasury, before - gold);
                }
            }
            _ if v.phase == Phase::Opponents => {
                s.advance(256);
            }
            _ => return asked,
        }
    }
}

fn name(pay: bool) -> &'static str {
    if pay {
        "paid"
    } else {
        "refused"
    }
}

/// The other process: the open question restored, answered, played on.
fn replay(scenario: &Scenario, dir: &Path) {
    let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
    let open = read("open");
    std::thread::scope(|threads| {
        for pay in [false, true] {
            let (open, wanted) = (&open, read(name(pay)));
            threads.spawn(move || {
                let mut s = scenario.restore(open);
                assert!(s.checkpoint(DEPS) == *open, "the open question");
                play_on(&mut s, pay);
                assert!(s.checkpoint(DEPS) == wanted, "{}", name(pay));
            });
        }
    });
    std::fs::write(dir.join("replayed"), std::process::id().to_string()).unwrap();
}

#[test]
fn a_ransom_asked_of_the_west_romans_replays_in_a_fresh_process() {
    let Some(scenario) = Scenario::read() else {
        return;
    };
    if let Some(dir) = std::env::var_os(REPLAY) {
        return replay(&scenario, Path::new(&dir));
    }
    let dir = std::env::temp_dir().join(format!("tot-ransom-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let keep = |name: &str, text: String| std::fs::write(dir.join(name), text).unwrap();

    // Both games run through without a restore.
    let asked: Vec<_> = std::thread::scope(|threads| {
        let (scenario, keep) = (&scenario, &keep);
        let games: Vec<_> = [false, true]
            .into_iter()
            .map(|pay| {
                threads.spawn(move || {
                    let mut s = scenario.first_question();
                    if pay {
                        keep("open", s.checkpoint(DEPS));
                    }
                    let asked = play_on(&mut s, pay);
                    keep(name(pay), s.checkpoint(DEPS));
                    let owned = |c: &&engine::player::CityView| c.owner == WEST_ROMANS;
                    let v = s.view().observation;
                    eprintln!(
                        "{}: asked {asked:?}; turn {}, {} gold, {} cities",
                        name(pay),
                        v.turn,
                        v.treasury,
                        v.cities.iter().filter(owned).count()
                    );
                    asked
                })
            })
            .collect();
        games.into_iter().map(|g| g.join().unwrap()).collect()
    });
    assert_eq!(asked[0][0], asked[1][0], "one question, two answers");
    assert_eq!(asked[0][0].0, "Eburacum");

    let child = std::process::Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "a_ransom_asked_of_the_west_romans_replays_in_a_fresh_process",
        ])
        .env(REPLAY, &dir)
        .output()
        .unwrap();
    let ran = std::fs::read_to_string(dir.join("replayed"));
    std::fs::remove_dir_all(&dir).unwrap();
    let told = String::from_utf8_lossy(&child.stdout).into_owned();
    assert!(child.status.success(), "{told}");
    assert_ne!(ran.unwrap(), std::process::id().to_string());
}
