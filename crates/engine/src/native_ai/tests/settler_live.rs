//! Whole Settler decisions of `original-units-1` games, held against the original: every so many decisions the
//! world before it is kept, exported for `tools/ai_settler_live_check.py`, and decided by the driver.

use super::land_whole::{engine_row, export_rules, export_slots, export_world};
use super::settler_whole::{is_settler, settler_overlays};
use super::{rules, Bytes};
use crate::campaign::{AiPolicy, Campaign};
use crate::newgame::NewGameConfig;
use crate::worldgen::WorldConfig;
use crate::WorldState;
use std::cell::RefCell;
use std::env;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufWriter, Write};
use tot_kit::Rules;

const SEEDS: u32 = 8;
const ROUNDS: u32 = 300;
/// One decision in this many is kept, and every one of every fiftieth turn.
const EVERY: u32 = 47;
const WHOLE_TURN: u16 = 50;

struct Watch {
    seen: u32,
    kept: Vec<(WorldState, usize)>,
}

thread_local! {
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
}

/// Called before every decision of the unit AI.
pub(in crate::native_ai) fn watch(world: &WorldState, rules: &Rules, unit: usize) {
    WATCH.with_borrow_mut(|watch| {
        let Some(watch) = watch else {
            return;
        };
        if is_settler(rules, world.units[unit].type_id) {
            watch.seen += 1;
            let whole_turn = (world.turn as u16).is_multiple_of(WHOLE_TURN);
            if whole_turn || watch.seen.is_multiple_of(EVERY) {
                watch.kept.push((world.clone(), unit));
            }
        }
    });
}

/// The fixture's rules, or the installation's own when the probe names them.
pub(super) fn live_rules() -> Rules {
    match env::var_os("TOTENGINE_LIVE_RULES") {
        Some(path) => tot_kit::parse_rules(&tot_kit::latin1(&std::fs::read(path).unwrap())),
        None => rules(),
    }
}

fn decisions(seed: u32, rules: &Rules) -> Vec<(WorldState, usize)> {
    WATCH.with_borrow_mut(|watch| {
        *watch = Some(Watch {
            seen: 0,
            kept: Vec::new(),
        })
    });
    let config = NewGameConfig {
        gameplay_seed: seed,
        world: WorldConfig {
            seed,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut campaign =
        Campaign::with_policy(config, rules.clone(), AiPolicy::OriginalUnits1).unwrap();
    campaign.advance(ROUNDS).unwrap();
    WATCH.with_borrow_mut(|watch| watch.take().unwrap().kept)
}

#[test]
#[ignore = "native oracle input export, invoked by tools/ai_settler_live_check.py"]
fn export_settler_live_worlds() {
    let rules = live_rules();
    let path = env::var_os("TOTENGINE_LIVE_EXPORT").expect("path to the scratch overlay file");
    let games: Vec<_> = std::thread::scope(|scope| {
        let games: Vec<_> = (1..=SEEDS)
            .map(|seed| {
                (
                    seed,
                    scope.spawn({
                        let rules = &rules;
                        move || decisions(seed, rules)
                    }),
                )
            })
            .collect();
        games
            .into_iter()
            .map(|(seed, game)| (seed, game.join().unwrap()))
            .collect()
    });
    let mut out = BufWriter::new(File::create(&path).unwrap());
    let mut ours = String::new();
    export_rules(&mut out, &rules);
    for (seed, kept) in games {
        for (n, (world, slot)) in kept.into_iter().enumerate() {
            writeln!(out, "world {}", world.units.len()).unwrap();
            export_world(&mut out, &world, &rules);
            settler_overlays(&mut out, &world, &rules);
            let bytes = Bytes::for_visit(&rules, &world, slot);
            export_slots(&mut out, &world, seed * 100_000 + n as u32, vec![slot]);
            let row = decided(&world, &rules, &bytes, slot);
            writeln!(ours, "{}", row).unwrap();
        }
    }
    out.flush().unwrap();
    std::fs::write(path.to_str().unwrap().to_owned() + ".engine", ours).unwrap();
}

/// The driver's answer in the probe's words; an effect the world has taken in is named.
fn decided(world: &WorldState, rules: &Rules, bytes: &Bytes, slot: usize) -> String {
    let mut after = world.clone();
    let civ = after.units[slot].owner;
    after.run_native_ai(rules, None, civ, slot, bytes);
    if after.units[slot].id == world.units[slot].id {
        return engine_row(world, rules, bytes, slot);
    }
    let tally = after.native_ai.unwrap().tally;
    let founded =
        tally.settler_foundings > world.native_ai.as_ref().unwrap().tally.settler_foundings;
    if founded { "found-city" } else { "remove-unit" }.to_string()
}
