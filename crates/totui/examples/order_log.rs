//! `order_log HOME PART [TURNS] [POLICY]`: plays the scenarios whose path contains PART, watched, with POLICY (`builtin-1`) in every
//! seat and seed 1, for TURNS turns (to the scenario's deadline), and prints for each the last turn, the seconds, the count of orders and a hash of
//! the whole order log. Two builds that print the same hash gave the same orders and the same checksums each turn.
use engine::campaign::AiPolicy;
use std::path::Path;
use std::time::Instant;
use totui::resources::list_scenarios;
use totui::watched::Watched;

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let usage = "usage: order_log HOME PART [TURNS] [POLICY]";
    let (home, part) = args.next().zip(args.next()).ok_or(usage)?;
    let turns: i16 = args
        .next()
        .map_or(Ok(i16::MAX), |n| n.parse())
        .map_err(|_| usage)?;
    let policy = args.next().unwrap_or(AiPolicy::BuiltIn1.id().into());
    let policy = AiPolicy::parse(&policy)?;
    let home = Path::new(&home);
    for path in list_scenarios(home) {
        if !path.to_ascii_lowercase().ends_with(".scn") || !path.contains(&part) {
            continue;
        }
        let scenario = Watched::load(home, &home.join(&path))?;
        let mut game = scenario.session(policy.into(), None, 1)?;
        let begun = game.view().observation.turn;
        let start = Instant::now();
        let limit = scenario.saved.calendar.map_or(0, |c| c.maximum_turns as i16);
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
    Ok(())
}
