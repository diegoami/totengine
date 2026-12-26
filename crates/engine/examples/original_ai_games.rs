//! What eight long games of a policy come to: units by kind, cities, buildings, wonders, wars, and
//! units that never move. The table every change to the original AI is measured with
//! (`docs/autonomous-run.md`). Usage: `Rules.txt SEED POLICY [ROUNDS [tribes]]`; seeds 1 to 8, 520 rounds.
//! `tribes` also gives the civs names, city styles and leaders' genders; the leaders are the same without it.
//!
//! A second line for each hundred rounds has the governments held (civ-rounds since the last one, Anarchy
//! to Democracy), and per civ alive its government, rates (tax, luxuries, science) and advances. A third has the
//! pairs of living civs by how they stand (strangers, in contact, cease-fire, peace, alliance, war), summed
//! over the rounds since the last one and now.
use engine::{
    campaign::{AiPolicy, Campaign},
    newgame::NewGameConfig,
    tribes::{Options, Tribes},
    worldgen::WorldConfig,
};
use std::collections::HashMap;

const KINDS: [&str; 6] = [
    "fighters", "ships", "aircraft", "settlers", "envoys", "other",
];

const STANDS: [&str; 6] = [
    "strangers",
    "contact",
    "cease-fire",
    "peace",
    "alliance",
    "war",
];

/// How two civs stand, by the first one's treaty word.
fn stand(word: u32) -> usize {
    match word {
        w if w & 0x2000 != 0 => 5,
        w if w & 8 != 0 => 4,
        w if w & 4 != 0 => 3,
        w if w & 2 != 0 => 2,
        w => (w & 1) as usize,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u32 = args[2].parse().unwrap();
    let policy = AiPolicy::parse(&args[3]).unwrap();
    let rounds: u32 = args.get(4).map_or(520, |r| r.parse().unwrap());
    let rules = tot_kit::parse_rules(&tot_kit::latin1(&std::fs::read(&args[1]).unwrap()));
    let options = Options {
        tribes: match args.get(5).map(String::as_str) {
            Some("tribes") => Tribes::Rivals,
            _ => Tribes::None,
        },
        ..Default::default()
    };
    let config = NewGameConfig {
        options,
        gameplay_seed: seed,
        world: WorldConfig {
            seed,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut campaign = Campaign::with_policy(config, rules.clone(), policy).unwrap();
    let mut owners = HashMap::new();
    let mut still: HashMap<u32, ((u16, u16), u32)> = HashMap::new();
    let (mut changed_hands, mut empty_city_rounds) = (0, 0);
    let (mut held, mut changes) = ([0u32; 7], 0);
    let mut last = campaign.game.world.governments;
    let mut stood = [0u32; 6];
    for round in 1..=rounds {
        campaign.advance(1).unwrap();
        let ended = campaign.rounds() < round;
        if ended {
            println!(
                "seed {seed} ended after round {}: {:?}",
                campaign.rounds(),
                campaign.outcome()
            );
        }
        let w = &campaign.game.world;
        let cities: Vec<_> = w.cities.iter().filter(|c| c.city_id != 0).collect();
        for (slot, c) in w.cities.iter().enumerate().filter(|(_, c)| c.city_id != 0) {
            let owner = c.owner & 15;
            if owners
                .insert((slot, c.city_id), owner)
                .is_some_and(|o| o != owner)
            {
                changed_hands += 1;
            }
        }
        empty_city_rounds += cities
            .iter()
            .filter(|c| {
                !w.units
                    .iter()
                    .any(|u| u.id != 0 && (u.x, u.y) == (c.x, c.y))
            })
            .count();
        let mut stands = [0u32; 6];
        for (k, &a) in w.living_civs().iter().enumerate() {
            for &b in &w.living_civs()[k + 1..] {
                stands[stand(w.diplomacy[usize::from(a)][usize::from(b)])] += 1;
            }
        }
        for (sum, now) in stood.iter_mut().zip(stands) {
            *sum += now;
        }
        for civ in w.living_civs() {
            let (now, before) = (w.governments[usize::from(civ)], &mut last[usize::from(civ)]);
            held[usize::from(now)] += 1;
            changes += u32::from(now != *before);
            *before = now;
        }
        let (mut count, mut idle) = ([0; 6], [0; 6]);
        for u in w.units.iter().filter(|u| u.id != 0) {
            let id = usize::from(u.type_id);
            let kind = match (rules.unit_domain(id), rules.unit_role(id)) {
                (Some(1), _) => 2,
                (Some(2), _) => 1,
                (_, Some(0 | 1)) => 0,
                (_, Some(5)) => 3,
                (_, Some(6 | 7)) => 4,
                _ => 5,
            };
            let seen = still.entry(u.id).or_insert(((u.x, u.y), round));
            if seen.0 != (u.x, u.y) {
                *seen = ((u.x, u.y), round);
            }
            count[kind] += 1;
            idle[kind] += u32::from(round - seen.1 >= 20);
        }
        if round % 100 == 0 || round == rounds || ended {
            let units: Vec<_> = (0..6)
                .map(|k| format!("{} {} (still {})", KINDS[k], count[k], idle[k]))
                .collect();
            println!(
                "{} seed {seed} round {round}: {}, civs {}, cities {}, population {}, buildings {}, wonders {}, advances {}, hands {changed_hands}, empty {empty_city_rounds}",
                policy.id(),
                units.join(", "),
                w.living_civs().len(),
                cities.len(),
                cities.iter().map(|c| i64::from(c.size)).sum::<i64>(),
                cities
                    .iter()
                    .flat_map(|c| c.buildings.iter())
                    .map(|b| b.count_ones())
                    .sum::<u32>(),
                w.wonders.iter().filter(|&&c| c >= 0).count(),
                w.research.iter().map(|r| i64::from(r.acquired)).sum::<i64>(),
            );
            let civs: Vec<_> = w
                .living_civs()
                .into_iter()
                .map(|civ| {
                    let c = usize::from(civ);
                    let (science, tax) = (w.science_rates[c], w.tax_rates[c]);
                    format!(
                        "{civ}: g{} {tax}/{}/{science} {}",
                        w.governments[c],
                        10 - tax - science,
                        w.research[c].acquired
                    )
                })
                .collect();
            println!(
                "civs seed {seed} round {round}: held {held:?} changes {changes} | {}",
                civs.join(" | ")
            );
            held = [0; 7];
            let pairs: Vec<_> = (0..6)
                .map(|k| format!("{} {} {}", STANDS[k], stood[k], stands[k]))
                .collect();
            println!("pairs seed {seed} round {round}: {}", pairs.join(", "));
            stood = [0; 6];
        }
        if ended {
            break;
        }
    }
    if let Some(ai) = &campaign.game.world.native_ai {
        println!("seed {seed} {:?}", ai.tally);
    }
}
