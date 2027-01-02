//! A new game on a generated world for a program's seat, by one word in the scenario's place: `new:KIND[:SIZE[:CIVS[:PLACE]]]`, as
//! `new:original:normal:5`. KIND is a word of [`Kind::word`]; SIZE is `small`, `normal` (without one), `large`, or the map's own
//! two numbers as the original writes them (`50x80`); CIVS is how many play, the seat's among them (5 without one).
//! With PLACE the seat's people is a chosen one, as a person chooses on that page, and stands in this place, 1 to 7, whatever CIVS
//! is; the seed says which of the three peoples of that place.
//!
//! The rest is as the page for a new game has it chosen: every people by lot, Prince, Restless Tribes, half the world land. The
//! seed is that of the world and of the play.
use crate::resources::Resources;
use engine::human::{Command, HumanSession};
use engine::kinds::Kind;
use engine::lineup::LineUp;
use engine::newgame::NewGameConfig;
use engine::tribes::{Options, Player, Tribes};
use engine::worldgen::WorldConfig;
use serde_json::{json, Value};
use std::path::Path;

const LAND: u8 = 47;
const PLACES: u8 = 7;
/// As the page for a new game has them: Prince, and Restless Tribes.
const LEVEL: u8 = 2;
const BARBARIANS: u8 = 2;

/// A new game as a record has it: all its settings, in the engine's own words, so that the very same one begins again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct World {
    pub config: NewGameConfig,
    /// Its cities are named from the lists of the installation.
    pub names: bool,
}

impl World {
    /// The new game that this one began as; `None` for a scenario.
    pub fn of(s: &HumanSession) -> Option<Self> {
        let named = |c: Option<Command>| matches!(c, Some(Command::CityNames { .. }));
        Some(Self {
            config: *s.new_game()?,
            names: s.given(0).take(4).any(named),
        })
    }

    pub fn parse(v: &Value) -> Result<Self, String> {
        let setup = v["setup"].as_str().ok_or("its world has no setup")?;
        let config =
            NewGameConfig::from_descriptor(setup).map_err(|why| format!("its world: {why}"))?;
        Ok(Self {
            config,
            names: v["city_names"] == true,
        })
    }

    pub fn words(&self) -> Value {
        json!({"setup": self.config.descriptor(), "city_names": self.names})
    }

    /// Kind, size and number of sides, in the word that [`parse`] reads.
    pub fn word(&self) -> String {
        let c = &self.config;
        let size = match (c.world.width / 2, c.world.height) {
            (40, 50) => "small".into(),
            (50, 80) => "normal".into(),
            (75, 120) => "large".into(),
            (w, h) => format!("{w}x{h}"),
        };
        format!("new:{}:{size}:{}", c.options.kind.word(), c.civilizations)
    }
}

/// Whether this is the word of a new game and no scenario's path.
pub fn is_one(word: &str) -> bool {
    word.starts_with("new:")
}

/// The game that the word means.
pub fn parse(word: &str, seed: u64) -> Result<NewGameConfig, String> {
    let bad = |what: &str| format!("{word}: {what}; as new:original:normal:5");
    let mut parts = word.split(':').skip(1);
    let kind = parts.next().unwrap_or_default();
    let kind = Kind::ALL.into_iter().find(|k| k.word() == kind);
    let kind = kind.ok_or_else(|| bad("no such kind of game"))?;
    let (width, height) = match parts.next().unwrap_or("normal") {
        "small" => (40, 50),
        "normal" => (50, 80),
        "large" => (75, 120),
        own => (own.split_once('x'))
            .and_then(|(w, h)| Some((w.parse::<u16>().ok()?, h.parse::<u16>().ok()?)))
            .filter(|(w, h)| [w, h].iter().all(|n| (20..=250).contains(*n)))
            .ok_or_else(|| bad("no such size"))?,
    };
    let civs = parts.next().unwrap_or("5").parse::<u8>().ok();
    let civs = civs.filter(|c| (2..=7).contains(c));
    let civilizations = civs.ok_or_else(|| bad("2 to 7 civilizations play"))?;
    let place = parts.next().map(|p| p.parse::<u8>().ok());
    let place = place.map(|p| p.filter(|p| (1..=7).contains(p)));
    let place = place.map(|p| p.ok_or_else(|| bad("a place is 1 to 7")));
    let place = place.transpose()?;
    if parts.next().is_some() {
        return Err(bad("too many parts"));
    }
    let seed = u32::try_from(seed).map_err(|_| bad("its seed is too large"))?;
    // Three peoples have each colour, and the colour is the place.
    let people = |place: u8| Player {
        leader: place - 1 + PLACES * (seed % 3) as u8,
        female: false,
        style: None,
        name: None,
        people: None,
        adjective: None,
        titles: Default::default(),
        rivals: Default::default(),
    };
    Ok(NewGameConfig {
        world: WorldConfig {
            // The engine counts a row's squares twice.
            width: 2 * width,
            height,
            land_percent: LAND,
            seed,
        },
        gameplay_seed: seed,
        civilizations,
        difficulty: LEVEL,
        options: Options {
            kind,
            barbarians: BARBARIANS,
            tribes: place.map_or(Tribes::Rivals, |p| Tribes::Player(people(p))),
            ..Options::default()
        },
    })
}

/// The files of this kind of game.
pub fn load(home: &Path, config: &NewGameConfig) -> Result<Resources, String> {
    if let Some(pack) = config.options.pack {
        return Err(format!(
            "it was played with the modpack {}, which only the client can show",
            pack.name.as_str()
        ));
    }
    Resources::load_kind(home, config.options.kind)
}

/// The game as it begins in the client, against one player in all other seats; `unwanted` are corrections it does without.
pub fn begin(
    resources: &Resources,
    world: World,
    civ: u8,
    opponents: LineUp,
    unwanted: u64,
) -> Result<HumanSession, String> {
    let policy = opponents.against(civ).alike();
    let policy = policy.ok_or("on a generated world one policy plays all others")?;
    let config = world.config;
    let (rules, events) = (resources.rules.clone(), resources.kind_events());
    let mut s = HumanSession::generated_with_events(config, rules, events, civ, policy)?;
    match world.names {
        true => super::before_the_first_turn(&mut s, unwanted)?,
        false => s.ask_corrections_but(unwanted)?,
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The judge's figures agree with what the seat is told of itself, and the seat is told of no other side.
    #[test]
    fn the_judge_sees_all_sides_and_the_seat_its_own() {
        use crate::resources::Resources;
        use crate::seat::voice::Voice;
        let home = std::path::PathBuf::from(std::env::var("CIVTOT_HOME").unwrap_or_default());
        if !home.join("Original").is_dir() {
            eprintln!("skipped: needs the installation in CIVTOT_HOME");
            return;
        }
        let config = parse("new:original:small:3", 5).unwrap();
        let resources: Resources = load(&home, &config).unwrap();
        let opponents = LineUp::parse("original-units-1").unwrap();
        let world = World {
            config,
            names: true,
        };
        let s = begin(&resources, world, 1, opponents, 0).unwrap();
        let tally = s.tally();
        assert_eq!(tally.iter().map(|t| t.civ).collect::<Vec<_>>(), [1, 2, 3]);
        assert!(tally.iter().all(|t| t.settlers > 0 && t.cities == 0));
        let mut voice = Voice::of_a_world(&resources, &Default::default(), 1);
        let hello = voice.hello(&s);
        assert_eq!(hello["scenario"]["file"], serde_json::Value::Null);
        let advances = hello["advances"].as_array().unwrap();
        // Each advance names those it requires, by their numbers.
        let currency = advances.iter().find(|a| a["name"] == "Currency").unwrap();
        let needs = currency["requires"][0].as_u64().unwrap() as usize;
        assert_eq!(advances[needs]["name"], "Bronze Working");
        let state = voice.state(&s, "turn");
        let known = state["civ"]["advances"].as_array().unwrap().len();
        assert_eq!(known, tally[0].advances);
        assert_eq!(state["civ"]["gold"], tally[0].gold);
        let settlers = state["units"].as_array().unwrap().len();
        assert!(settlers >= tally[0].settlers);
        assert!(state.get("ships").is_none(), "nobody has begun one");
        // Other corrections than these are not asked for.
        let without = begin(&resources, world, 1, opponents, !0).unwrap();
        assert_eq!(
            without.corrections_in_force() & !s.corrections_in_force(),
            0
        );
        assert_ne!(without.corrections_in_force(), s.corrections_in_force());
    }

    #[test]
    fn a_word_names_the_game() {
        let usual = parse("new:original", 7).unwrap();
        let words = usual.descriptor();
        assert!(words.contains(" 100 80 47 7 7 5 2 "), "{words}");
        assert!(words.ends_with("barbarians=2 tribes=1"), "{words}");
        assert_eq!(parse("new:original:normal:5", 7).unwrap(), usual);
        assert_eq!(parse("new:original:50x80:5", 7).unwrap(), usual);
        let other = parse("new:scifi:60x90:3", 8).unwrap();
        let named = (other.options.kind, other.world.width, other.world.height);
        assert_eq!(named, (Kind::ScienceFiction, 120, 90));
        assert_eq!((other.civilizations, other.world.seed), (3, 8));
        // A people in a place of its own, one of the three that have its colour.
        for seed in 0..3 {
            let chosen = parse("new:original:normal:5:6", seed).unwrap();
            let Tribes::Player(p) = chosen.options.tribes else {
                panic!("no people is chosen");
            };
            assert_eq!(u64::from(p.leader), 5 + 7 * seed);
        }
        for wrong in [
            "new:",
            "new:other",
            "new:original:huge",
            "new:original:10x80",
            "new:original:small:1",
            "new:original:small:8",
            "new:original:small:5:0",
            "new:original:small:5:8",
            "new:original:small:5:5:5",
        ] {
            assert!(parse(wrong, 1).is_err(), "{wrong}");
        }
        assert!(parse("new:original", 1 << 32).is_err());
        assert!(is_one("new:original") && !is_one("Scenario/new/a.scn"));
    }
}
