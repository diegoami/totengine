use engine::{human::*, newgame::NewGameConfig};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let rules = tot_kit::parse_rules(&tot_kit::latin1(&std::fs::read(&a[1]).unwrap()));
    if a[2] == "w" {
        for seed in 1..=3u32 {
            let mut c = NewGameConfig {
                gameplay_seed: seed,
                ..Default::default()
            };
            c.world.seed = seed;
            let mut s = HumanSession::generated(c, rules.clone(), 1).unwrap();
            for n in 0..12u64 {
                while let Some(Decision::Research { id, available, .. }) = s.view().decision {
                    let r = Request {
                        civ: 1,
                        revision: s.view().revision,
                        id: 1000 * (n + 1) + s.view().revision,
                        command: Command::Research {
                            decision: id,
                            advance: available[0],
                        },
                    };
                    s.submit(r).unwrap();
                }
                let r = Request {
                    civ: 1,
                    revision: s.view().revision,
                    id: 1000 * (n + 1) + 500,
                    command: Command::EndTurn,
                };
                s.submit(r).unwrap();
                s.advance(4096);
            }
            std::fs::write(format!("{}/h{seed}.cth", a[3]), s.checkpoint("x")).unwrap();
        }
    } else {
        for seed in 1..=3 {
            let t = std::fs::read_to_string(format!("{}/h{seed}.cth", a[3])).unwrap();
            println!(
                "human {seed}: {:?}",
                HumanSession::restore(rules.clone(), "x", &t).map(|_| "loads")
            );
        }
    }
}
