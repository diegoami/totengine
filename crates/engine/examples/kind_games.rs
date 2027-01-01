//! Whole games of the original's other kinds ([`engine::kinds`]) among computer players, with the events of the kind.
//!
//! cargo run --release -p engine --example kind_games -- INSTALLATION KIND POLICY FIRST_SEED LAST_SEED TURNS [twice]
//!
//! KIND is extended, scifi or fantasy. One line a game: how it ended, who lives, cities and units on each map, how often units were on
//! another map than their people's own, and the mark of the order log. With `twice` every game is played twice and must have
//! the same mark.
use engine::campaign::AiPolicy;
use engine::events::EventEngine;
use engine::human::HumanSession;
use engine::kinds::Kind;
use engine::newgame::NewGameConfig;
use engine::several_maps::map_of;
use engine::tribes::{Options, Tribes};
use engine::worldgen::WorldConfig;
use std::path::{Path, PathBuf};

fn inside(folder: &Path, name: &str) -> Option<PathBuf> {
    let entries = std::fs::read_dir(folder).ok()?.flatten();
    let same = |e: &std::fs::DirEntry| e.file_name().to_string_lossy().eq_ignore_ascii_case(name);
    entries.into_iter().find(same).map(|e| e.path())
}

fn mark(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    })
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let kind = Kind::ALL.into_iter().find(|k| k.word() == args[2]).unwrap();
    let policy = AiPolicy::parse(&args[3]).unwrap();
    let [first, last, turns]: [u32; 3] = std::array::from_fn(|n| args[4 + n].parse().unwrap());
    let folder = inside(Path::new(&args[1]), kind.folder()).expect("the folder of the kind");
    let text =
        |name: &str| inside(&folder, name).map(|p| tot_kit::latin1(&std::fs::read(p).unwrap()));
    let rules = tot_kit::parse_rules(&text("Rules.txt").unwrap());
    let events = || {
        let text = text("Events.txt")?;
        let file = tot_kit::parse_events(&text).ok()?;
        let events = EventEngine::new(file).with_apart(tot_kit::parse_events_apart(&text).ok());
        Some(events.with_original(tot_kit::parse_events_as_original(&text).ok()))
    };
    for seed in first..=last {
        let config = NewGameConfig {
            world: WorldConfig {
                seed,
                ..Default::default()
            },
            gameplay_seed: seed,
            civilizations: 7,
            difficulty: (seed % 6) as u8,
            options: Options {
                kind,
                barbarians: (seed % 4) as u8,
                tribes: Tribes::Rivals,
                ..Default::default()
            },
        };
        let play = || {
            let begun = std::time::Instant::now();
            let made = HumanSession::watch_generated_with_events(
                config,
                rules.clone(),
                events(),
                1,
                policy,
            );
            let mut s = match made {
                Ok(s) => s,
                Err(why) => {
                    println!("{} seed {seed}: no world: {why}", kind.word());
                    return None;
                }
            };
            let mut away = 0;
            let mut turn = 0;
            while s.advance(256) > 0 {
                let view = s.view();
                if view.observation.turn == turn {
                    continue;
                }
                turn = view.observation.turn;
                let units = view.observation.units.iter();
                away += units.filter(|u| map_of(u.y) != 0).count();
                if turn >= turns as i16 {
                    break;
                }
            }
            let view = s.view();
            let of = |ys: Vec<u16>| {
                let mut maps = vec![0; s.maps()];
                ys.into_iter().for_each(|y| maps[map_of(y)] += 1);
                maps
            };
            let o = &view.observation;
            println!(
                "{} seed {seed}: turn {turn}, {:?}, cities {:?} units {:?} away {away}, mark {:016x}, {:.1} s{}",
                kind.word(),
                view.phase,
                of(o.cities.iter().map(|c| c.y).collect()),
                of(o.units.iter().map(|u| u.y).collect()),
                mark(s.order_log()),
                begun.elapsed().as_secs_f64(),
                view.ending.map_or(String::new(), |e| format!(", {e:?}")),
            );
            Some(mark(s.order_log()))
        };
        let one = play();
        if args.get(7).is_some() {
            assert_eq!(one, play(), "the same seed is the same game");
        }
    }
}
