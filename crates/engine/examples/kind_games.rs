//! Whole games of the original's other kinds ([`engine::kinds`]) among computer players, with the events of the kind.
//!
//! cargo run --release -p engine --example kind_games -- INSTALLATION KIND POLICY FIRST_SEED LAST_SEED TURNS [twice] [large]
//!
//! KIND is extended, scifi or fantasy. Two lines a game: how it ended, cities and units on each map, how often units were on
//! another map than the first, and the mark of the order log; then what the computers did, per map and by turn. With `twice`
//! every game is played twice and must have the same mark; `large` takes the original's largest world instead of the normal one.
use engine::campaign::AiPolicy;
use engine::events::EventEngine;
use engine::human::HumanSession;
use engine::kinds::Kind;
use engine::newgame::NewGameConfig;
use engine::several_maps::map_of;
use engine::tribes::{Options, Tribes};
use engine::worldgen::WorldConfig;
use engine::WorldState;
use std::collections::{BTreeMap, HashMap};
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

/// What the computers did on each map, told by comparing one turn with the next: a unit that was made and lost between is not seen.
struct Told {
    units: HashMap<(usize, u32), (u8, usize)>,
    cities: HashMap<(usize, u32), (u8, usize)>,
    /// Where each unit slot stood when a turn began: for the fights of the log.
    slots: Vec<HashMap<usize, usize>>,
    /// The turn of the first city of a map, and whose it was.
    settled: Vec<Option<i16>>,
    first_of: Vec<Option<u8>>,
    founded: Vec<u32>,
    taken: Vec<u32>,
    fought: Vec<u32>,
    /// Units that were on one map and then on another.
    crossed: BTreeMap<(usize, usize), u32>,
    /// Squares of each map with a transporter at the end.
    ways: Vec<usize>,
    advances: BTreeMap<usize, i16>,
}

/// The advances that end a game or open the way: Transcendence, the EarthGate and a few that the events wait for.
const MARKED: [usize; 5] = [13, 66, 79, 81, 99];

impl Told {
    fn new(maps: usize) -> Self {
        Self {
            units: HashMap::new(),
            cities: HashMap::new(),
            slots: Vec::new(),
            settled: vec![None; maps],
            first_of: vec![None; maps],
            founded: vec![0; maps],
            taken: vec![0; maps],
            fought: vec![0; maps],
            crossed: BTreeMap::new(),
            ways: Vec::new(),
            advances: BTreeMap::new(),
        }
    }

    fn turn(&mut self, turn: i16, world: &WorldState) {
        let units: HashMap<_, _> = (world.units.iter().enumerate())
            .filter(|(_, u)| u.id != 0)
            .map(|(n, u)| ((n, u.id), (u.owner, map_of(u.y))))
            .collect();
        for (id, (_, map)) in &units {
            if let Some((_, before)) = self.units.get(id).filter(|u| u.1 != *map) {
                *self.crossed.entry((*before, *map)).or_default() += 1;
            }
        }
        self.slots.resize(turn as usize + 1, HashMap::new());
        self.slots[turn as usize] = units.iter().map(|(id, u)| (id.0, u.1)).collect();
        self.units = units;
        let cities: HashMap<_, _> = (world.cities.iter().enumerate())
            .map(|(n, c)| ((n, c.city_id), (c.owner as u8, map_of(c.y))))
            .collect();
        for (id, (owner, map)) in &cities {
            match self.cities.get(id) {
                None => self.founded[*map] += 1,
                Some((before, _)) if before != owner => self.taken[*map] += 1,
                _ => {}
            }
            self.settled[*map].get_or_insert(turn);
            self.first_of[*map].get_or_insert(*owner);
        }
        self.cities = cities;
        for advance in MARKED {
            if (1..8).any(|civ| world.techs[civ][advance / 8] >> (advance % 8) & 1 != 0) {
                self.advances.entry(advance).or_insert(turn);
            }
        }
    }

    /// The fights that a computer chose, by where its unit stood when the turn began.
    fn fights(&mut self, log: &str) {
        let fight = |l: &&str| l.ends_with(" fought") || l.contains(" = attack ");
        for line in log.lines().filter(fight) {
            let words: Vec<&str> = line.split(' ').collect();
            // "T 43 C 6 unit-ai = unit-ai 6 fought", "T 43 C 6 move 6 12 20 = attack won".
            let slot = words[if words[4] == "move" { 5 } else { 7 }];
            let (Ok(turn), Ok(slot)) = (words[1].parse::<usize>(), slot.parse()) else {
                continue;
            };
            if let Some(map) = self.slots.get(turn).and_then(|s| s.get(&slot)) {
                self.fought[*map] += 1;
            }
        }
    }
}

impl std::fmt::Display for Told {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "first city {:?}, founded {:?}, taken {:?}, fights {:?}, crossed {:?}, ways {:?}, advances {:?}",
            self.settled,
            self.founded,
            self.taken,
            self.fought,
            self.crossed,
            self.ways,
            self.advances
        )
    }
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
    let large = args.iter().any(|a| a == "large");
    for seed in first..=last {
        let config = NewGameConfig {
            world: WorldConfig {
                seed,
                width: if large { 150 } else { 80 },
                height: if large { 120 } else { 50 },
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
            let mut told = Told::new(s.maps());
            // How long each round takes, for somebody who waits for the others.
            let (mut rounds, mut since) = (Vec::new(), std::time::Instant::now());
            while s.advance(256) > 0 {
                let view = s.view();
                if view.observation.turn == turn {
                    continue;
                }
                turn = view.observation.turn;
                rounds.push(since.elapsed().as_secs_f64());
                since = std::time::Instant::now();
                let units = view.observation.units.iter();
                away += units.filter(|u| map_of(u.y) != 0).count();
                told.turn(turn, s.watched_board().unwrap());
                if turn >= turns as i16 {
                    break;
                }
            }
            let part = |n: usize| {
                let of = &rounds[n * rounds.len() / 4..(n + 1) * rounds.len() / 4];
                of.iter().sum::<f64>() / of.len().max(1) as f64
            };
            let most = rounds.iter().copied().fold(0., f64::max);
            let long = rounds.iter().filter(|&&r| r > 2.5).count();
            let quarters = [0, 1, 2, 3].map(|n| format!("{:.2}", part(n))).join(" ");
            println!("  seconds a round, by quarters of the game: {quarters}, at most {most:.2}, {long} above 2.5");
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
            told.fights(s.order_log());
            let (wide, high) = (o.w2, o.h);
            let squares = (0..high).flat_map(|y| (y & 1..wide).step_by(2).map(move |x| (x, y)));
            let way = |map| {
                let at = squares.clone();
                at.filter(|&at| s.transporter_kind(map, at).is_some())
                    .count()
            };
            told.ways = (0..s.maps()).map(way).collect();
            let who: Vec<_> = (told.first_of.iter())
                .map(|civ| civ.map(|civ| s.watched_name(civ)))
                .collect();
            println!("  {told}, ships {:?}, first {who:?}", s.ship_news());
            Some(mark(s.order_log()))
        };
        let one = play();
        if args.iter().any(|a| a == "twice") {
            assert_eq!(one, play(), "the same seed is the same game");
        }
    }
}
