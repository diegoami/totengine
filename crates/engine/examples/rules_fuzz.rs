//! Rules with random damage, as a modpack may have them: each is refused with a sentence or played for some turns, never a panic.
//!
//! cargo run --release -p engine --example rules_fuzz -- RULES.txt FIRST LAST TURNS
use engine::campaign::AiPolicy;
use engine::human::HumanSession;
use engine::kinds::Kind;
use engine::newgame::NewGameConfig;
use engine::tribes::{Name, Options, Pack, Tribes};
use engine::worldgen::WorldConfig;
use std::collections::BTreeMap;

struct Lot(u64);

impl Lot {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as usize % n.max(1)
    }
}

fn damaged(text: &str, lot: &mut Lot) -> String {
    let mut lines: Vec<String> = text.lines().map(String::from).collect();
    for _ in 0..1 + lot.below(6) {
        let at = lot.below(lines.len());
        if lines[at].starts_with(';') || lines[at].trim().is_empty() {
            continue;
        }
        match lot.below(8) {
            0 => {
                lines.remove(at);
            }
            1 => {
                let line = lines[at].clone();
                lines.insert(at, line);
            }
            2 => {
                let end = lot.below(lines[at].chars().count());
                lines[at] = lines[at].chars().take(end).collect();
            }
            _ => {
                let mut words: Vec<String> = lines[at].split(',').map(String::from).collect();
                let word = lot.below(words.len());
                words[word] = match lot.below(6) {
                    0 => "-1".into(),
                    1 => "0".into(),
                    2 => "32767".into(),
                    3 => "-32768".into(),
                    4 => "nil".into(),
                    _ => lot.below(300).to_string(),
                };
                lines[at] = words.join(",");
            }
        }
    }
    lines.join("\n")
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let text = tot_kit::latin1(&std::fs::read(&args[1]).unwrap());
    let [first, last, turns]: [u64; 3] = std::array::from_fn(|n| args[2 + n].parse().unwrap());
    let mut said: BTreeMap<String, usize> = BTreeMap::new();
    let mut panics = 0;
    std::panic::set_hook(Box::new(|what| eprintln!("PANIC {what}")));
    for seed in first..=last {
        let out = std::panic::catch_unwind(|| {
            let rules = tot_kit::parse_rules(&damaged(&text, &mut Lot(seed * 7_919 + 1)));
            Kind::Original.check_pack(&rules)?;
            let config = NewGameConfig {
                world: WorldConfig {
                    seed: seed as u32,
                    ..Default::default()
                },
                gameplay_seed: seed as u32,
                civilizations: 5,
                difficulty: (seed % 6) as u8,
                options: Options {
                    pack: Some(Pack {
                        mark: 1,
                        name: Name::new("x")?,
                    }),
                    barbarians: 2,
                    tribes: Tribes::Rivals,
                    ..Default::default()
                },
            };
            let policy = AiPolicy::parse(["builtin-1", "original-units-1"][(seed % 2) as usize])?;
            let mut game =
                HumanSession::watch_generated_with_events(config, rules, None, 1, policy)?;
            while game.advance(256) > 0 && (game.view().observation.turn as u64) < turns {}
            Ok::<_, String>("played".to_string())
        });
        match out {
            Ok(Ok(words) | Err(words)) => *said.entry(words).or_default() += 1,
            Err(_) => {
                panics += 1;
                eprintln!("seed {seed}");
            }
        }
    }
    for (words, n) in said {
        println!("{n:6} {words}");
    }
    println!("{panics} panics");
}
