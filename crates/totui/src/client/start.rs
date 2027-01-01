//! A watched game from the command line, without a click:
//! `totplay --watch=FallRome/ROMFALL.scn --seed=16 --bots=original-units-1`. Both clients take the same words. It is
//! what the start box does when "Watch" is chosen there: the same files, seed and bots play the same game. With `--play` in
//! place of `--watch` a person plays it, as after "Begin".
//!
//! A word that does not fit is answered with what is wrong and what would fit, and nothing starts.

use super::ending::Question;
use super::watch::{Follow, Started};
use super::*;
use engine::lineup::LineUp;
use std::ffi::OsString;

const USAGE: &str = "\
To watch a scenario play itself:
  --watch=FILE   the scenario, from the Test of Time folder: --watch=FallRome/ROMFALL.scn
  --seed=N       the same seed plays the same game; without it a random one
  --bots=WHO     who plays: original-units-1, builtin-1, or a mixture (the default is that of the start box)
  --follow=CIV   whom the camera follows: a civilization's name or number, or everybody
  --speed=1..4   slow, normal, fast, fastest
  --difficulty=N the level, 0 Chieftain to 5 Deity; without it the one its author made it for
  --barbarians=N the barbarians' level, 0 villages only to 3 raging hordes; without it the author's
  --totpp=WHAT   the rules the scenario asks ToTPP for: scenario (followed, the default) or off
  --film         only the map, with captions and the civs (the key H)
  --turn=N       plays on to this turn at once, without telling (the key G)
To play a scenario yourself:
  --play=FILE    the scenario, in place of --watch; with --seed, --bots, --difficulty, --barbarians and --totpp as above
  --as=CIV       whom you play: a civilization's name or number (the default is that of the start box)
To watch a recorded game, where one side is played by its orders:
  --replay=FILE  the file with its orders, in place of --watch, --play, --seed, --bots, --difficulty and --barbarians
CIVTOT_HOME names the Test of Time folder.";

const BOTS: &str = "\
These fit: original-units-1 (the original's AI) and builtin-1 (ToTEngine's own), for all civilizations, \
or with others for single ones by their number: original-units-1,3=builtin-1. For single ones there are also builtin-2 \
(ToTEngine's new one) and, where the scenario has one of ours, character-1";

/// What `--watch` and the words with it ask for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Watch {
    file: String,
    /// A person plays it; else it is watched.
    play: bool,
    /// Whom the person plays.
    own: Option<String>,
    /// The orders of a recorded game, in place of a scenario.
    replay: Option<String>,
    /// Shown although the scenario here is of another edition: the person has said so.
    anyway: bool,
    seed: Option<u64>,
    bots: Option<LineUp>,
    follow: Option<String>,
    /// From 0, slow, to 3.
    speed: Option<usize>,
    film: bool,
    /// Whether the scenario's ToTPP rules are followed, if a word says it.
    totpp: Option<bool>,
    /// The level, if not the one of the file.
    difficulty: Option<u8>,
    barbarians: Option<u8>,
    turn: Option<i16>,
}

/// Takes the words about watching out of a client's `args` and leaves the others in their order.
/// `None` without `--watch`.
pub fn watch_of(args: &mut Vec<OsString>) -> Result<Option<Watch>, String> {
    let (mut watch, mut file, mut seen) = (Watch::default(), None, Vec::new());
    let mut rest = Vec::new();
    for arg in args.drain(..) {
        let word = arg.to_string_lossy().into_owned();
        let (name, value) = match word.split_once('=') {
            Some((name, value)) => (name, Some(value.trim())),
            None => (word.as_str(), None),
        };
        if ![
            "--watch",
            "--play",
            "--as",
            "--replay",
            "--seed",
            "--bots",
            "--follow",
            "--speed",
            "--film",
            "--turn",
            "--totpp",
            "--difficulty",
            "--barbarians",
        ]
        .contains(&name)
        {
            rest.push(arg);
            continue;
        }
        if seen.iter().any(|s| s == name) {
            return Err(format!("{name} is there twice.\n\n{USAGE}"));
        }
        seen.push(name.to_string());
        let needs = || format!("{name} needs a value, as in {name}=...\n\n{USAGE}");
        if name == "--film" {
            if value.is_some() {
                return Err(format!("--film takes no value.\n\n{USAGE}"));
            }
            watch.film = true;
            continue;
        }
        let value = value.filter(|v| !v.is_empty()).ok_or_else(needs)?;
        match name {
            "--watch" => file = Some(value.to_string()),
            "--play" => (file, watch.play) = (Some(value.to_string()), true),
            "--as" => watch.own = Some(value.to_string()),
            "--replay" => watch.replay = Some(value.to_string()),
            "--seed" => {
                let seed = value.parse();
                watch.seed = Some(seed.map_err(|_| {
                    format!("--seed={value}: a seed is a whole number from 0, as in --seed=16")
                })?);
            }
            "--bots" => {
                let bots = LineUp::parse(value);
                watch.bots = Some(bots.map_err(|why| format!("--bots={value}: {why}.\n{BOTS}"))?);
            }
            "--barbarians" => {
                let level = value.parse().ok().filter(|b| *b <= 3);
                watch.barbarians = Some(level.ok_or_else(|| {
                    format!("--barbarians={value}: a level is a number from 0, villages only, to 3, raging hordes")
                })?);
            }
            "--difficulty" => {
                let level = value.parse().ok().filter(|d| *d <= 5);
                watch.difficulty = Some(level.ok_or_else(|| {
                    format!(
                        "--difficulty={value}: a level is a number from 0, Chieftain, to 5, Deity"
                    )
                })?);
            }
            "--totpp" => {
                watch.totpp = Some(match value {
                    "scenario" => true,
                    "off" => false,
                    _ => {
                        return Err(format!(
                            "--totpp={value}: scenario follows the rules the scenario asks ToTPP for, off does not"
                        ))
                    }
                });
            }
            "--turn" => {
                let turn = value.parse().ok().filter(|t| *t >= 0);
                watch.turn = Some(turn.ok_or_else(|| {
                    format!("--turn={value}: a turn is a whole number from 0, as in --turn=60")
                })?);
            }
            "--follow" => watch.follow = Some(value.to_string()),
            _ => {
                let speed = value.parse().ok().filter(|s| (1..=4).contains(s));
                let speed: usize = speed.ok_or_else(|| {
                    format!("--speed={value}: 1 is slow, 2 normal, 3 fast, 4 fastest")
                })?;
                watch.speed = Some(speed - 1);
            }
        }
    }
    *args = rest;
    if watch.replay.is_some() {
        let has = [
            "--watch",
            "--play",
            "--as",
            "--seed",
            "--bots",
            "--totpp",
            "--difficulty",
            "--barbarians",
        ];
        if let Some(word) = seen.iter().find(|s| has.contains(&s.as_str())) {
            return Err(format!(
                "{word} does not go with --replay: the file says it.\n\n{USAGE}"
            ));
        }
        return Ok(Some(watch));
    }
    let has = |word: &str| seen.iter().any(|s| s == word);
    if watch.play {
        let shown = ["--watch", "--follow", "--speed", "--film", "--turn"];
        if let Some(word) = shown.into_iter().find(|w| has(w)) {
            return Err(format!(
                "{word} does not go with --play: you play it yourself.\n\n{USAGE}"
            ));
        }
    } else if has("--as") {
        return Err(format!("--as goes with --play=FILE.\n\n{USAGE}"));
    }
    match (file, seen.first()) {
        (Some(file), _) => Ok(Some(Watch { file, ..watch })),
        (None, Some(first)) => Err(format!(
            "{first} goes with --watch=FILE or --play=FILE.\n\n{USAGE}"
        )),
        (None, None) => Ok(None),
    }
}

/// The files to name when `wanted` is none: those with a part of its file name, else all scenarios. (The list has
/// saved games too.)
fn fitting<'a>(wanted: &str, all: &'a [String]) -> Vec<&'a String> {
    let name = |path: &str| {
        let file = path.rsplit('/').next().unwrap_or(path);
        let stem = file.rsplit_once('.').map_or(file, |f| f.0);
        stem.to_lowercase()
    };
    let wanted = name(wanted);
    let near = |path: &&String| {
        let path = path.to_lowercase();
        !wanted.is_empty() && (path.contains(&wanted) || wanted.contains(&name(&path)))
    };
    let some: Vec<_> = all.iter().filter(near).collect();
    match some.is_empty() {
        true => {
            let scenario = |p: &&String| p.to_lowercase().ends_with(".scn");
            all.iter().filter(scenario).collect()
        }
        false => some,
    }
}

impl Client {
    /// Starts what the command line asks for.
    pub fn watch_from_command(&mut self, watch: &Watch) -> Result<(), String> {
        if self.home.trim().is_empty() {
            return Err("This needs your Test of Time folder: set CIVTOT_HOME to it first.".into());
        }
        if let Some(file) = &watch.replay {
            let started = self.start_replay(file, watch.follow.as_deref(), watch.anyway)?;
            return match started {
                Started::Shows(follow) => self.begin_showing(follow, watch),
                Started::OtherEdition(said) => {
                    self.ask_other_edition(said, watch);
                    Ok(())
                }
            };
        }
        let file = self.scenario_named(&watch.file).map_err(|why| {
            let word = if watch.play { "--play" } else { "--watch" };
            format!("{word}={}: {why}", watch.file)
        });
        let file = file?;
        let wrong = |why: String| match watch.play {
            true => format!("{file} cannot be played: {why}"),
            false => format!("{file} cannot be watched: {why}"),
        };
        self.pick_scenario(&file).map_err(wrong)?;
        let Some(Modal::ScenarioStart(mut choice)) = self.modal.take() else {
            return Err(wrong("the client has no start box for it".into()));
        };
        let civs: Vec<_> = (choice.preflight.civs.iter())
            .map(|c| (c.civ, c.name.clone()))
            .collect();
        choice.civ = choice.usual;
        if let Some(who) = &watch.own {
            let own = named(who, &civs).ok_or_else(|| no_such("--as", who, &civs, ""))?;
            choice.civ = civs.iter().position(|c| c.0 == own).unwrap_or(choice.civ);
            choice.settle();
        }
        if let Some(mut bots) = watch.bots {
            if watch.play {
                bots = bots.against(choice.own_civ());
                let none = |civ: &u8| bots.characters() & !choice.characters & 1 << civ != 0;
                if let Some(civ) = (1..8).find(none) {
                    return Err(wrong(format!(
                        "there is no character for civilization {civ}"
                    )));
                }
            }
            can_play(&bots, &choice).map_err(wrong)?;
            (choice.seats, choice.given) = (Some(bots), !watch.play);
        }
        choice.keeps_seats = false;
        choice.totpp_rules = watch.totpp.unwrap_or(true);
        let asked = watch.difficulty.is_some() || watch.barbarians.is_some();
        if asked && choice.difficulty.filed.is_none() {
            return Err(wrong(
                "a saved game goes on at its own difficulty, with its own barbarians".into(),
            ));
        }
        choice.difficulty.choose(watch.difficulty);
        choice.barbarians.choose(watch.barbarians);
        if watch.play {
            return self.start_scenario_with(&choice, watch.seed).map_err(wrong);
        }
        let follow = (watch.follow.as_deref())
            .map(|who| followed(who, &civs))
            .transpose()?;
        if let Some(seed) = watch.seed {
            self.seed = seed.to_string();
        }
        self.start_watching(&choice).map_err(wrong)?;
        self.begin_showing(follow, watch)
    }

    /// The record was made with another edition of the scenario than the one here.
    fn ask_other_edition(&mut self, said: String, watch: &Watch) {
        self.open(Modal::OtherEdition {
            question: Question {
                title: "Another edition of this scenario".into(),
                text: vec![said, "Watch it all the same?".into()],
                yes: "Watch it [Enter]".into(),
                no: "Not now [Esc]".into(),
            },
            watch: Box::new(watch.clone()),
        });
    }

    /// It is to be watched all the same.
    pub(super) fn watch_other_edition(&mut self, watch: &Watch) {
        self.modal = None;
        let watch = Watch {
            anyway: true,
            ..watch.clone()
        };
        if let Err(why) = self.watch_from_command(&watch) {
            self.show_start_error(&why);
        }
    }

    fn begin_showing(&mut self, follow: Option<Follow>, watch: &Watch) -> Result<(), String> {
        self.show_from(follow, watch.speed, watch.film);
        // The events of the opening turn, before the first round takes their place.
        self.sync_notices();
        self.go_to_turn(watch.turn)
    }

    /// The listed scenario of this name, whatever the case and the slashes.
    pub(super) fn scenario_named(&self, wanted: &str) -> Result<String, String> {
        let home = Path::new(self.home.trim());
        let all = crate::resources::list_scenarios(home);
        if all.is_empty() {
            return Err(format!(
                "There is no scenario in {}. Is CIVTOT_HOME your Test of Time folder?",
                home.display()
            ));
        }
        let plain = |path: &str| path.replace('\\', "/").to_lowercase();
        // A path that begins with the folder itself is meant as well.
        let folder = plain(&home.to_string_lossy());
        let given = plain(wanted);
        let short = given
            .strip_prefix(folder.trim_end_matches('/'))
            .unwrap_or(&given);
        let short = short.trim_start_matches("./").trim_start_matches('/');
        if let Some(found) = all.iter().find(|path| plain(path) == short) {
            return Ok(found.clone());
        }
        // One of the further starts of a scenario, which are listed nowhere: a recorded game names the one it began from.
        if short.ends_with(".alt") {
            let starts = crate::resources::list_starts(home);
            if let Some(found) = starts.into_iter().find(|path| plain(path) == short) {
                return Ok(found);
            }
        }
        const SHOWN: usize = 30;
        let fit = fitting(&given, &all);
        let mut lines: Vec<String> = (fit.iter().take(SHOWN))
            .map(|path| format!("  {path}"))
            .collect();
        if fit.len() > SHOWN {
            lines.push(format!("  and {} more", fit.len() - SHOWN));
        }
        Err(format!(
            "there is no scenario {wanted} in {}. These fit:\n{}",
            home.display(),
            lines.join("\n")
        ))
    }

    /// Puts what went wrong on the screen, where nobody sees the standard error.
    pub fn show_start_error(&mut self, why: &str) {
        let lines = why.lines().filter(|l| !l.is_empty());
        self.open(Modal::Notice {
            title: "This cannot be started",
            lines: lines.map(str::to_string).collect(),
        });
    }
}

/// Whether every bot of the line-up can play this file.
fn can_play(bots: &LineUp, choice: &scenario::ScenarioChoice) -> Result<(), String> {
    use AiPolicy::{Character1, OriginalUnits1};
    let original = (1..8).any(|civ| matches!(bots.of(civ), OriginalUnits1 | Character1));
    if !original || choice.offers_original() {
        return Ok(());
    }
    // The start box says it in the same words.
    let mut gaps = choice.preflight.gaps.iter();
    let why = gaps.find(|gap| gap.contains("The original's AI"));
    let why = why.map_or("The original's AI cannot play it", String::as_str);
    Err(format!("{why}. --bots=builtin-1 may do"))
}

pub(super) fn followed(who: &str, civs: &[(u8, String)]) -> Result<Follow, String> {
    if ["everybody", "all"]
        .iter()
        .any(|w| who.eq_ignore_ascii_case(w))
    {
        return Ok(Follow::Everybody);
    }
    let found = named(who, civs).map(Follow::Civ);
    found.ok_or_else(|| no_such("--follow", who, civs, ", everybody"))
}

/// The civ of this name or number.
fn named(who: &str, civs: &[(u8, String)]) -> Option<u8> {
    let same = |(civ, name): &&(u8, String)| {
        who.parse() == Ok(*civ) || who.to_lowercase() == name.trim().to_lowercase()
    };
    civs.iter().find(same).map(|c| c.0)
}

fn no_such(word: &str, who: &str, civs: &[(u8, String)], more: &str) -> String {
    let names: Vec<_> = civs
        .iter()
        .map(|(n, name)| format!("{name} ({n})"))
        .collect();
    format!(
        "{word}={who}: no such civilization. These fit: {}{more}",
        names.join(", ")
    )
}
