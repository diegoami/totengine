//! The opening of generated games: cities, population, advances and Settlers per civ at a round, one line a
//! game and a mean at the end. Usage: `Rules.txt POLICY DIFFICULTY ROUND FIRST_SEED LAST_SEED`. The original's
//! one witness is `Original/Ph_Auto.SAV`: 2.5 cities per computer civ at turn 45, difficulty 4.
use engine::{
    campaign::{AiPolicy, Campaign},
    newgame::NewGameConfig,
    worldgen::WorldConfig,
};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let rules = tot_kit::parse_rules(&tot_kit::latin1(&std::fs::read(&args[1]).unwrap()));
    let policy = AiPolicy::parse(&args[2]).unwrap();
    let n = |k: usize| -> u32 { args[k].parse().unwrap() };
    let mut sums = [0.0; 6];
    for seed in n(5)..=n(6) {
        let config = NewGameConfig {
            difficulty: n(3) as u8,
            gameplay_seed: seed,
            world: WorldConfig {
                seed,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut campaign = Campaign::with_policy(config, rules.clone(), policy).unwrap();
        let known = |w: &engine::WorldState| -> u32 {
            w.techs.iter().flatten().map(|b| b.count_ones()).sum()
        };
        let first = known(&campaign.game.world);
        let started = campaign.game.world.units.len();
        campaign.advance(n(4)).unwrap();
        let w = &campaign.game.world;
        let civs = config.civilizations;
        let cities: Vec<_> = w
            .cities
            .iter()
            .filter(|c| c.city_id != 0 && c.owner & 15 != 0)
            .collect();
        let row = [
            cities.len() as u32,
            cities.iter().map(|c| u32::from(c.size)).sum(),
            known(w),
            w.living_civs().len() as u32,
            first,
            started as u32,
        ]
        .map(|v| f64::from(v) / f64::from(civs));
        println!("seed {seed}: cities {:.2} people {:.2} advances {:.2} alive {:.2} | at the start advances {:.2} units {:.2}", row[0], row[1], row[2], row[3], row[4], row[5]);
        for (sum, v) in sums.iter_mut().zip(row) {
            *sum += v / f64::from(n(6) - n(5) + 1);
        }
    }
    println!("mean per civ: cities {:.2} people {:.2} advances {:.2} alive {:.2} | at the start advances {:.2} units {:.2}", sums[0], sums[1], sums[2], sums[3], sums[4], sums[5]);
}
