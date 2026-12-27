//! A person's seat against a policy (row 9): how long the wait after End Turn is, and what the computer civs say
//! and do to the person. Usage: `Rules.txt SEED POLICY [TURNS [idle|play|guarded [large]]]`. The person is `builtin-1` behind a person's
//! commands; `idle` gives no orders, and
//! `guarded` keeps the person alive for the late rounds: at each End Turn the foreign units beside its cities are
//! taken off the map, which no game does. The times are the machine's; everything else is the same in every run.
#[path = "../tests/pilot/mod.rs"]
mod pilot;

use engine::{
    campaign::AiPolicy,
    human::{Dispatch, HumanSession, Phase},
    newgame::NewGameConfig,
    worldgen::WorldConfig,
};
use std::{collections::BTreeMap, time::Instant};

fn clear_the_gates(w: &mut engine::WorldState, _: &tot_kit::Rules) {
    let homes: Vec<(u16, u16)> = (w.cities.iter())
        .filter(|c| c.city_id != 0 && c.owner == 1)
        .map(|c| (c.x, c.y))
        .collect();
    let near = |x: u16, y: u16| homes.iter().any(|h| x.abs_diff(h.0) + y.abs_diff(h.1) <= 6);
    for u in &mut w.units {
        if u.id != 0 && u.owner != 1 && near(u.x, u.y) {
            u.id = 0;
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u32 = args[2].parse().unwrap();
    let policy = AiPolicy::parse(&args[3]).unwrap();
    let turns: i16 = args.get(4).map_or(520, |t| t.parse().unwrap());
    let rules = tot_kit::parse_rules(&tot_kit::latin1(&std::fs::read(&args[1]).unwrap()));
    // The clients' largest world, with seven civs.
    let large = args.get(6).is_some_and(|a| a == "large");
    let config = NewGameConfig {
        gameplay_seed: seed,
        difficulty: 2,
        world: if large {
            WorldConfig {
                seed,
                width: 150,
                height: 120,
                ..Default::default()
            }
        } else {
            WorldConfig {
                seed,
                ..Default::default()
            }
        },
        civilizations: if large { 7 } else { 5 },
        ..Default::default()
    };
    let mut s = HumanSession::generated_with_policy(config, rules.clone(), 1, policy).unwrap();
    // It gives in to everybody, to live long.
    let mut pilot = pilot::Pilot::new(&rules, 1, |_, _| true);
    let guarded = args.get(5).is_some_and(|a| a == "guarded");
    pilot.idle = args.get(5).is_some_and(|a| a == "idle");
    let (mut waits, mut wait, mut longest_step) = (Vec::new(), 0., 0f64);
    let (mut steps, mut most_steps, mut shown) = (0, 0, 0f64);
    let (mut seen, mut told, mut last, mut given) = (0, BTreeMap::new(), 1, 0);
    loop {
        let phase = s.phase();
        match phase {
            Phase::Opponents => {
                let start = Instant::now();
                // As the clients do.
                steps += s.advance(32);
                let took = start.elapsed().as_secs_f64();
                longest_step = longest_step.max(took);
                wait += took;
            }
            Phase::Human => {
                // A late empire's own orders take the example longer than the opponents'.
                given = if s.view().observation.turn == last {
                    given + 1
                } else {
                    0
                };
                let idle = pilot.idle;
                pilot.idle |= given > 40;
                let turn = s.view().observation.turn;
                pilot.step(&mut s);
                if guarded && s.phase() == Phase::Opponents && turn == last {
                    s.edit_world_for_tests(clear_the_gates);
                }
                pilot.idle = idle;
            }
            _ => {}
        }
        let start = Instant::now();
        let v = s.view();
        shown = shown.max(start.elapsed().as_secs_f64());
        for n in &v.dispatches[v.dispatches.len() - (v.dispatch_serial - seen) as usize..] {
            let name = match n {
                Dispatch::Spoke { key, .. } => (*key).into(),
                Dispatch::Attacked { won, .. } => format!("attack won {won}"),
                Dispatch::CityLost { razed, .. } => format!("city lost, razed {razed}"),
                Dispatch::SneakAttack { .. } => "sneak attack".into(),
                Dispatch::Bribed { .. } => "bribed".into(),
                Dispatch::Mission { deed, .. } => format!("{deed:?}"),
                Dispatch::Wonder { work, .. } => format!("wonder {work:?}"),
                Dispatch::Pact { pact, .. } => format!("others: {pact:?}"),
                other => {
                    let text = format!("{other:?}");
                    text.split(' ').next().unwrap_or_default().into()
                }
            };
            *told.entry(name).or_insert(0) += 1;
        }
        seen = v.dispatch_serial;
        let turn = v.observation.turn;
        if turn != last {
            waits.push(wait);
            (wait, last) = (0., turn);
            (most_steps, steps) = (most_steps.max(steps), 0);
        }
        let over = !matches!(phase, Phase::Human | Phase::Opponents) || turn > turns;
        if waits.len() == 50 || over {
            waits.sort_by(f64::total_cmp);
            let n = waits.len().max(1);
            for (key, yes) in pilot.asked.drain(..) {
                *told.entry(format!("{key} {yes}")).or_insert(0) += 1;
            }
            let stands: Vec<String> = (v.contacts.iter())
                .map(|c| format!("{}:{:?}", c.civilization, c.relationship))
                .collect();
            println!(
                "seed {seed} turn {turn} wait s mean {:.2} median {:.2} most {:.2} longest step {:.2} view {shown:.4} orders a round {most_steps} cities {} {} {told:?}",
                waits.iter().sum::<f64>() / n as f64,
                waits.get(n / 2).unwrap_or(&0.),
                waits.last().unwrap_or(&0.),
                longest_step,
                v.cities.len(),
                stands.join(" "),
            );
            waits.clear();
            told.clear();
            (longest_step, most_steps, shown) = (0., 0, 0.);
        }
        if over {
            println!("seed {seed} over at turn {turn}: {phase:?}");
            return;
        }
    }
}
