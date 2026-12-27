//! `order_log HOME PART [TURNS] [LINEUP] [SEED]`: plays the scenarios whose path contains PART, watched, with LINEUP
//! (`builtin-1`; one with exceptions is `builtin-1,1=original-units-1`) and SEED (1), for TURNS turns (to the scenario's
//! deadline), and prints for each the last turn, the seconds, the count of orders and a hash of the whole order log. PART
//! `generated` is a generated game with the installation's rules, map and play by SEED. Two builds that print the same
//! hash gave the same orders and the same checksums each turn.
use engine::human::HumanSession;
use engine::lineup::LineUp;
use std::path::Path;
use std::time::Instant;
use totui::resources::list_scenarios;
use totui::watched::Watched;

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: order_log HOME PART [TURNS] [LINEUP] [SEED]";
    let (home, part) = args.next().zip(args.next()).ok_or(usage)?;
    let turns: i16 = args
        .next()
        .map_or(Ok(i16::MAX), |n| n.parse())
        .map_err(|_| usage)?;
    let lineup = args.next().unwrap_or("builtin-1".into());
    let lineup = LineUp::parse(&lineup)?;
    let seed = args
        .next()
        .map_or(Ok(1), |n| n.parse())
        .map_err(|_| usage)?;
    let home = Path::new(&home);
    if part == "generated" {
        let text = std::fs::read(home.join("Rules.txt")).map_err(|e| e.to_string())?;
        let rules = tot_kit::parse_rules(&String::from_utf8_lossy(&text));
        let mut config = engine::newgame::NewGameConfig::default();
        (config.world.seed, config.gameplay_seed) = (seed as u32, seed as u32);
        let mut game = HumanSession::watch_generated(config, rules, 1, lineup)?;
        play(&format!("generated {seed}"), &mut game, turns, i16::MAX);
        return Ok(());
    }
    for path in list_scenarios(home) {
        if !path.to_ascii_lowercase().ends_with(".scn") || !path.contains(&part) {
            continue;
        }
        let scenario = Watched::load(home, &home.join(&path))?;
        let mut game = scenario.session(lineup, None, seed)?;
        let limit = scenario.saved.calendar.map_or(0, |c| c.maximum_turns);
        play(&path, &mut game, turns, limit);
    }
    Ok(())
}

fn play(path: &str, game: &mut HumanSession, turns: i16, limit: i16) {
    let begun = game.view().observation.turn;
    let start = Instant::now();
    let last = begun.saturating_add(turns).min(limit.max(begun));
    while game.view().observation.turn < last && game.advance(4096) > 0 {}
    let seconds = start.elapsed().as_secs_f64();
    let log = game.order_log();
    let hash = log.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    });
    let (turn, orders) = (game.view().observation.turn, log.lines().count());
    println!("{path}: turns {begun} to {turn}, {seconds:.1} s, {orders} lines, {hash:016x}");
}
