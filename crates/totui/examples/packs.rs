//! Every modpack of a folder, read and played by computers to the end of the game: one line for each, kind and policy.
//!
//! cargo run --release -p totui --example packs -- INSTALLATION FOLDER [NAME]
//!
//! FOLDER has the folder `Mods`; with NAME only the modpacks whose title has that word.
use engine::campaign::AiPolicy;
use engine::human::HumanSession;
use engine::newgame::NewGameConfig;
use engine::tribes::{Options, Tribes};
use engine::worldgen::WorldConfig;
use std::path::Path;
use totui::resources::{packs, Resources};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let home = Path::new(&args[1]);
    let found = packs::find(home, &Path::new(&args[2]).join("saves"));
    for archive in &found.archives {
        println!(
            "{}: an archive, unpacked by us: {}",
            archive.name, archive.zip
        );
    }
    let word = args.get(3).map_or("", String::as_str);
    for pack in found.packs.iter().filter(|p| p.title.contains(word)) {
        println!(
            "{}: {:?}, unused {:?}, {:?}",
            pack.title, pack.changes, pack.unused, pack.fault
        );
        for kind in pack.kinds() {
            let (resources, word) = match Resources::load_pack(home, pack, kind) {
                Ok(loaded) => loaded,
                Err(why) => {
                    println!("  {}: {why}", kind.word());
                    continue;
                }
            };
            // Pictures alone leave the game what it is.
            if !word.rules() {
                println!("  {}: pictures read", kind.word());
                continue;
            }
            for policy in ["builtin-1", "original-units-1"] {
                let config = NewGameConfig {
                    world: WorldConfig {
                        seed: 3,
                        ..Default::default()
                    },
                    gameplay_seed: 3,
                    civilizations: 7,
                    difficulty: 2,
                    options: Options {
                        kind,
                        pack: Some(word),
                        barbarians: 1,
                        tribes: Tribes::Rivals,
                        ..Default::default()
                    },
                };
                let policy_of = AiPolicy::parse(policy).unwrap();
                let play = || {
                    let begun = HumanSession::watch_generated_with_events(
                        config,
                        resources.rules.clone(),
                        resources.kind_events(),
                        1,
                        policy_of,
                    );
                    let mut game = begun?;
                    while game.advance(256) > 0 {}
                    let view = game.view();
                    let o = &view.observation;
                    let end = view.ending.map(|e| e.cause);
                    Ok::<_, String>((
                        format!(
                            "turn {}, {} cities, {} units, {end:?}",
                            o.turn,
                            o.cities.len(),
                            o.units.len()
                        ),
                        game.order_log().len(),
                        game.view().observation.techs,
                    ))
                };
                let (one, two) = (play(), play());
                assert_eq!(one, two, "the same seed is the same game");
                let said = one.map_or_else(|why| why, |played| played.0);
                println!("  {} {policy}: {said}", kind.word());
            }
        }
    }
}
