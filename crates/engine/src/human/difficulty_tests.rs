//! A scenario begun at another level than that of its file ([`ScenarioStart::difficulty`]), with those of the installation.
use super::*;
use crate::campaign::AiPolicy;
use crate::scenario::is_scenario_file;

const RESOURCES: &str = "totengine-scenario-dependencies 1\n";
const ROME: &str = "Scenario/FallRome/ROMFALL.scn";

struct Files {
    path: String,
    save: Vec<u8>,
    rules: Rules,
    events: Option<tot_kit::EventFile>,
}

impl Files {
    fn of(path: &str) -> Option<Self> {
        let home = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from)?;
        let file = home.join(path);
        let save = std::fs::read(&file).ok()?;
        let beside = |wanted: &str| {
            let mut all = std::fs::read_dir(file.parent()?).ok()?.flatten();
            let found =
                all.find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(wanted))?;
            Some(tot_kit::latin1(&std::fs::read(found.path()).ok()?))
        };
        Some(Self {
            path: path.into(),
            save,
            rules: tot_kit::parse_rules(&beside("Rules.txt")?),
            events: beside("Events.txt").and_then(|t| tot_kit::parse_events(&t).ok()),
        })
    }

    fn events(&self) -> Option<crate::events::EventEngine> {
        self.events.clone().map(crate::events::EventEngine::new)
    }

    fn input(&self) -> ScenarioInput<'_> {
        ScenarioInput {
            path: &self.path,
            snapshot: &self.save,
            rules: self.rules.clone(),
            events: self.events(),
        }
    }

    fn filed(&self) -> u8 {
        tot_kit::parse_sav(&self.save).unwrap().difficulty
    }

    fn begin(&self, policy: AiPolicy, difficulty: Option<u8>) -> Result<HumanSession, String> {
        let start = ScenarioStart {
            all_maps: false,
            difficulty,
        };
        HumanSession::scenario_begun(self.input(), 1, policy, 7, RESOURCES, start)
    }

    fn watch(&self, difficulty: Option<u8>) -> HumanSession {
        let start = ScenarioStart {
            all_maps: false,
            difficulty,
        };
        let bot = AiPolicy::OriginalUnits1;
        HumanSession::watch_scenario_begun(self.input(), 1, bot, None, 7, (0, start)).unwrap()
    }

    fn restore(&self, text: &str) -> Result<HumanSession, String> {
        let files = Some((self.save.as_slice(), self.events()));
        HumanSession::restore_with(self.rules.clone(), RESOURCES, text, files)
    }
}

fn files() -> Option<Files> {
    let found = Files::of(ROME);
    if found.is_none() {
        eprintln!("skipping: the Fall of Rome is not installed");
    }
    found
}

/// Ends turns with the first of every choice.
fn play(s: &mut HumanSession, turns: i16) {
    let until = s.game.world.turn + turns;
    for _ in 0..100_000 {
        if s.game.world.turn >= until || s.game.world.game_over.is_some() {
            return;
        }
        if s.phase() != Phase::Human {
            s.advance(64);
            continue;
        }
        let v = s.view();
        let command = match v.decision {
            None => Command::EndTurn,
            Some(Decision::Research {
                id, ref available, ..
            }) => Command::Research {
                decision: id,
                advance: available[0],
            },
            Some(Decision::Emissary { id, .. }) => Command::AnswerEmissary {
                decision: id,
                yes: false,
            },
            Some(Decision::Talks { id, .. }) => Command::ReplyToTalks {
                decision: id,
                reply: TalksReply::Leave,
            },
            Some(other) => panic!("{other:?}"),
        };
        let request = Request {
            civ: v.observation.civ,
            revision: v.revision,
            id: s.next_request_id().unwrap(),
            command,
        };
        s.submit(request).unwrap();
    }
    panic!("no end");
}

fn setup(text: &str) -> &str {
    text.lines().find(|l| l.starts_with("setup ")).unwrap()
}

#[test]
fn the_setup_names_a_level_in_one_way_only() {
    let parse = |end: &str| ScenarioOrigin::parse(&format!("scenario 61 1 2 3{end}"));
    let chosen = |end: &str| parse(end).map(|o| (o.all_maps, o.difficulty));
    assert_eq!(chosen(""), Some((false, None)));
    assert_eq!(chosen(" difficulty=0"), Some((false, Some(0))));
    assert_eq!(chosen(" all-maps difficulty=5"), Some((true, Some(5))));
    for wrong in [
        " difficulty=6",
        " difficulty=",
        " difficulty=+1",
        " difficulty=01",
        " difficulty=1 all-maps",
        " difficulty=1 difficulty=1",
        " difficulty=1 ",
        " difficulty",
    ] {
        assert_eq!(chosen(wrong), None, "{wrong:?}");
    }
    for end in ["", " all-maps", " difficulty=3", " all-maps difficulty=3"] {
        assert_eq!(parse(end).unwrap().start().words(), end);
    }
}

/// A chosen level is played, saved, and played again from the save; the file's own leaves no trace.
#[test]
fn a_chosen_level_goes_through_a_save_and_its_replay() {
    let Some(f) = files() else { return };
    let filed = f.filed();
    for policy in [AiPolicy::BuiltIn1, AiPolicy::OriginalUnits1] {
        let mut plain = f.begin(policy, None).unwrap();
        let mut same = f.begin(policy, Some(filed)).unwrap();
        let level = if filed == 0 { 5 } else { 0 };
        let mut other = f.begin(policy, Some(level)).unwrap();
        assert_eq!((plain.difficulty(), other.difficulty()), (filed, level));
        for s in [&mut plain, &mut same, &mut other] {
            play(s, 3);
        }
        let [plain, same, text] = [&plain, &same, &other].map(|s| s.checkpoint(RESOURCES));
        assert_eq!(plain, same);
        assert!(!plain.contains("difficulty"));
        let word = format!(" difficulty={level}");
        assert!(setup(&text).ends_with(&word), "{}", setup(&text));
        assert!(other.game.log().lines().nth(1).unwrap().ends_with(&word));
        let mut again = f.restore(&text).unwrap();
        assert_eq!(again.difficulty(), level);
        assert_eq!(again.checkpoint(RESOURCES), text);
        // And both go on alike.
        play(&mut again, 2);
        play(&mut other, 2);
        assert_eq!(again.checkpoint(RESOURCES), other.checkpoint(RESOURCES));
        // Another level, none, or the file's own by name is another save.
        for changed in ["", " difficulty=2", &format!(" difficulty={filed}")] {
            assert!(f.restore(&text.replace(&word, changed)).is_err());
        }
    }
}

/// What goes by the level goes by the chosen one from the first moment on.
#[test]
fn the_rules_go_by_the_chosen_level() {
    let Some(f) = files() else { return };
    // A person's cities go by the level, a computer's by one of their own.
    let begin = |level| f.begin(AiPolicy::BuiltIn1, Some(level)).unwrap().game;
    let [easy, hard] = [0, 5].map(begin);
    let unhappy = |g: &Game| -> i32 {
        let own = |c: &(usize, &crate::City)| c.1.city_id != 0 && c.1.owner & 15 == 1;
        let cities = g.world.cities.iter().enumerate().filter(own);
        let of_city = |(i, _): (usize, &crate::City)| {
            g.world.city_happiness_stages_with_luxuries(&g.rules, i, 0)[0].unhappy
        };
        cities.map(of_city).sum()
    };
    assert!(unhappy(&easy) < unhappy(&hard));
    let rows = |g: &Game| g.world.shield_rows(&g.rules, 2);
    assert!(rows(&easy) > rows(&hard), "a computer builds dearer");
    // The level stands before the events of the opening turn and the first turn's start.
    for level in 0..=5 {
        assert_eq!(f.watch(Some(level)).difficulty(), level);
    }
}

#[test]
fn only_a_scenarios_file_is_asked_and_only_for_a_level() {
    let Some(f) = files() else { return };
    assert!(f
        .begin(AiPolicy::BuiltIn1, Some(6))
        .is_err_and(|why| why.contains("0 to 5")));
    let mut played = tot_kit::parse_sav(&f.save).unwrap();
    assert!(is_scenario_file(&played));
    let start = |difficulty| ScenarioStart {
        all_maps: false,
        difficulty,
    };
    let flags = (0..16).map(|bit| 1 << bit).find(|bit| {
        let mut save = tot_kit::parse_sav(&f.save).unwrap();
        save.research_settings.flags &= !bit;
        !is_scenario_file(&save)
    });
    played.research_settings.flags &= !flags.unwrap();
    let other = (played.difficulty + 1) % 6;
    assert!(start(Some(other)).level_for(&played).is_err());
    assert_eq!(start(Some(played.difficulty)).level_for(&played), Ok(None));
}

/// A game that nobody chose a level for is the one it was: the same moves with and without the file's own level named.
#[test]
fn a_watched_game_at_the_files_level_is_the_same_game() {
    let Some(f) = files() else { return };
    let boards = |level| {
        let mut s = f.watch(level);
        play_watched(&mut s, 4);
        s.game.world.checksum()
    };
    let filed = f.filed();
    assert_eq!(boards(None), boards(Some(filed)));
    assert_ne!(boards(None), boards(Some((filed + 3) % 6)));
}

fn play_watched(s: &mut HumanSession, turns: i16) {
    let until = s.game.world.turn + turns;
    while s.game.world.turn < until && s.watch_step().is_some() {}
}
