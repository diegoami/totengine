//! How many cities a generated world has room for under the original's founding rule, and how close the cities of
//! a game stand. Usage: `Rules.txt SEED [POLICY ROUND ..]`; the worlds are those of `original_ai_games`.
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
    println!();
    let Some((policy, rounds)) = args[3..].split_first() else {
        return;
    };
    let policy = AiPolicy::parse(policy).unwrap();
    let mut campaign = Campaign::with_policy(config, rules, policy).unwrap();
    for round in rounds {
        let round: u32 = round.parse().unwrap();
        campaign.advance(round - campaign.rounds()).unwrap();
        report(seed, campaign.rounds(), &campaign.game.world);
        if campaign.rounds() < round {
            break;
        }
    }
}

/// The cities at this round, and the land nobody claims.
fn report(seed: u32, round: u32, world: &WorldState) {
    let map = &world.map;
    let at: Vec<_> = world
        .cities
        .iter()
        .filter(|c| c.city_id != 0)
        .map(|c| (i32::from(c.x), i32::from(c.y), usize::from(c.owner & 7)))
        .collect();
    let (row, width) = (map.stored_w as i32, 2 * map.stored_w as i32);
    let near = |x: i32, y: i32, skip: usize| {
        let others = at.iter().enumerate().filter(|&(j, _)| j != skip);
        let steps = others.map(|(_, c)| diamond_distance(width, false, x, y, c.0, c.1));
        steps.min().unwrap_or(9999)
    };
    let mut apart = [0; 7];
    let mut by_civ = [0; 8];
    for (i, c) in at.iter().enumerate() {
        apart[near(c.0, c.1, i).clamp(1, 7) as usize - 1] += 1;
        by_civ[c.2] += 1;
    }
    let settled: Vec<u8> = at
        .iter()
        .map(|c| map.landmass[(c.1 * row + c.0 / 2) as usize])
        .collect();
    let (mut land, mut fertile, mut open, mut open_settled) = (0, 0, 0, 0);
    for (i, &terrain) in map.terrain.iter().enumerate() {
        if terrain == 10 || map.site_bits[i] != 0 {
            continue;
        }
        land += 1;
        if map.fertility[i] == 0 {
            continue;
        }
        fertile += 1;
        let (x, y) = (
            2 * (i as i32 % row) + ((i as i32 / row) & 1),
            i as i32 / row,
        );
        if allows(i32::from(map.fertility[i]), near(x, y, usize::MAX)) {
            open += 1;
            open_settled += u32::from(settled.contains(&map.landmass[i]));
        }
    }
    println!(
        "seed {seed} round {round}: cities {}, by civ {:?}, nearest city 1 to 7+ {apart:?}, unclaimed land {land}, unclaimed and worth something {fertile}, open to the rule {open}, of them on settled land {open_settled}",
        at.len(),
        &by_civ[1..]
    );
}

/// `0x5110d3`: the worth of the Settler's own tile against the distance of the nearest city.
fn allows(fertility: i32, near: i32) -> bool {
    let worth = fertility.max(8);
    15 - near <= if near <= 3 { worth.min(8) } else { worth }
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
                allows(i32::from(fertility[tile]), near)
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
