//! How many cities a generated world has room for under the original's founding rule, and how close the cities of
//! a game stand. Usage: `Rules.txt SEED [POLICY ROUNDS]`; the worlds are those of `original_ai_games`.
//!
//! The room: Settlers found where the tile's worth (`0x5703be`) reaches 8 and `15 - distance` of the nearest city
//! (`0x5110d3`, a tile within 3 counts as 8), and a founding claims its tiles. Sites are taken at random until
//! none is left, 40 times over.
use engine::{
    campaign::{AiPolicy, Campaign},
    newgame::NewGameConfig,
    placement::diamond_distance,
    worldgen::WorldConfig,
    yields::{RADIUS_DX, RADIUS_DY},
    WorldState,
};

const ORDERS: usize = 40;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let seed: u32 = args[2].parse().unwrap();
    let rules = tot_kit::parse_rules(&tot_kit::latin1(&std::fs::read(&args[1]).unwrap()));
    let config = NewGameConfig {
        gameplay_seed: seed,
        world: WorldConfig {
            seed,
            ..Default::default()
        },
        ..Default::default()
    };
    let start = engine::newgame::generate(config, &rules).unwrap();
    let land = start.map.terrain.iter().filter(|&&t| t != 10).count();
    let fertile = start.map.fertility.iter().filter(|&&f| f != 0).count();
    let mut draw = seed.wrapping_mul(2_654_435_761) | 1;
    let room: Vec<usize> = (0..ORDERS).map(|_| fill(&start, &mut draw)).collect();
    print!(
        "seed {seed}: land {land}, plains and grassland {fertile}, room for {:.1} cities ({} to {})",
        room.iter().sum::<usize>() as f64 / ORDERS as f64,
        room.iter().min().unwrap(),
        room.iter().max().unwrap()
    );
    if let [policy, rounds] = &args[3..] {
        let policy = AiPolicy::parse(policy).unwrap();
        let mut campaign = Campaign::with_policy(config, rules, policy).unwrap();
        campaign.advance(rounds.parse().unwrap()).unwrap();
        let world = &campaign.game.world;
        let at: Vec<_> = world
            .cities
            .iter()
            .filter(|c| c.city_id != 0)
            .map(|c| (i32::from(c.x), i32::from(c.y)))
            .collect();
        let width = 2 * world.map.stored_w as i32;
        let mut apart = [0; 8];
        for (i, a) in at.iter().enumerate() {
            let near = at.iter().enumerate().filter(|&(j, _)| j != i);
            let near = near.map(|(_, b)| diamond_distance(width, false, a.0, a.1, b.0, b.1));
            apart[near.min().unwrap_or(7).min(7) as usize] += 1;
        }
        print!(
            "; {} after {} rounds: {} cities, by distance of the nearest (1, 2, .. 7 or more) {:?}",
            policy.id(),
            campaign.rounds(),
            at.len(),
            &apart[1..]
        );
    }
    println!();
}

/// Cities founded at random open sites until there is none.
fn fill(world: &WorldState, draw: &mut u32) -> usize {
    let map = &world.map;
    let (row, height) = (map.stored_w as i32, map.stored_h as i32);
    let width = 2 * row;
    let mut fertility = map.fertility.clone();
    let mut claimed = vec![false; fertility.len()];
    let mut cities: Vec<(i32, i32)> = Vec::new();
    loop {
        let open: Vec<_> = (0..fertility.len() as i32)
            .map(|i| (2 * (i % row) + ((i / row) & 1), i / row))
            .filter(|&(x, y)| {
                let tile = (y * row + x / 2) as usize;
                if claimed[tile] || fertility[tile] == 0 {
                    return false;
                }
                let near = cities
                    .iter()
                    .map(|c| diamond_distance(width, false, x, y, c.0, c.1))
                    .min()
                    .unwrap_or(9999);
                let worth = i32::from(fertility[tile].max(8));
                15 - near <= if near <= 3 { worth.min(8) } else { worth }
            })
            .collect();
        if open.is_empty() {
            return cities.len();
        }
        *draw ^= *draw << 13;
        *draw ^= *draw >> 17;
        *draw ^= *draw << 5;
        let (x, y) = open[*draw as usize % open.len()];
        cities.push((x, y));
        let mut founded = world.clone();
        founded.map.fertility = fertility;
        founded.claim_founded_tiles((x as u16, y as u16), 1);
        fertility = founded.map.fertility;
        for (dx, dy) in RADIUS_DX.into_iter().zip(RADIUS_DY) {
            let ty = y + dy;
            if (0..height).contains(&ty) {
                claimed[(ty * row + (x + dx).rem_euclid(width) / 2) as usize] = true;
            }
        }
    }
}
