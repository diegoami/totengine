//! The site values in the installation's own saved games: the fertility of a map that was loaded, not
//! generated, and the claims every founding, worked tile and capture has left. The games generated here ran
//! with ToTPP's own `[Fertility]` patch, so their fertility is not the unpatched pass's.
use engine::fertility::{map_fertility, terrain_worth, Terrain};
use engine::yields::{RADIUS_DX, RADIUS_DY};
use engine::WorldState;
use std::path::PathBuf;

fn world(home: &std::path::Path, save: &str) -> WorldState {
    engine::boot(&tot_kit::parse_sav_file(&home.join(save)).unwrap(), 1)
}

/// The least `|dx| + |dy|` from a stored tile to a city; the 45 tiles of a founding lie within 6.
fn city_steps(w: &WorldState, tile: usize) -> i32 {
    let width = 2 * w.map.stored_w as i32;
    let y = (tile / w.map.stored_w) as i32;
    let x = 2 * (tile % w.map.stored_w) as i32 + (y & 1);
    w.cities
        .iter()
        .filter(|c| c.city_id != 0 && c.map_id == 0)
        .map(|c| {
            let dx = (x - i32::from(c.x)).abs();
            dx.min(width - dx) + (y - i32::from(c.y)).abs()
        })
        .min()
        .unwrap_or(i32::MAX)
}

#[test]
fn a_loaded_maps_fertility_is_the_passes() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    let w = world(&home, "Midgard/Oc_Auto.SAV");
    let rules = tot_kit::parse_rules(&tot_kit::latin1(
        &std::fs::read(home.join("Midgard/Rules.txt")).unwrap(),
    ));
    let m = &w.map;
    let tiles: Vec<u8> = (0..m.terrain.len())
        .map(|i| m.terrain[i] | (u8::from(m.special[i]) << 6) | (u8::from(m.river[i]) << 7))
        .collect();
    let (fertility, land) = map_fertility(
        &Terrain {
            width: 2 * m.stored_w as i32,
            height: m.stored_h as i32,
            flat: w.game_flags & 0x8000 != 0,
            resource_seed: m.resource_seed,
            tiles: &tiles,
            landmass: &m.landmass,
        },
        &terrain_worth(&rules),
    );
    let (mut away, mut near) = (0, 0);
    for tile in 0..tiles.len() {
        // A founding takes bit 8 away, a removal sets it: near a city only the low bits are the pass's.
        let mask = if city_steps(&w, tile) > 6 { 15 } else { 7 };
        assert_eq!(
            m.fertility[tile] & mask,
            fertility[tile] & mask,
            "tile {tile}"
        );
        away += usize::from(mask == 15);
        near += usize::from(mask == 7);
    }
    assert_eq!((away, near), (9747, 196));
    // The surface map's 64 landmasses; the words after them are the other three maps'.
    assert_eq!(m.fertile_land[..64], land[..64]);
}

#[test]
fn a_generated_games_cities_hold_their_radius() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    let w = world(&home, "Original/Ph_Auto.SAV");
    let m = &w.map;
    let mut tiles = 0;
    for c in w.cities.iter().filter(|c| c.city_id != 0 && c.map_id == 0) {
        for (dx, dy) in RADIUS_DX.into_iter().zip(RADIUS_DY) {
            let x = (i32::from(c.x) + dx).rem_euclid(2 * m.stored_w as i32);
            let tile = m
                .stored_index(x as u16, (i32::from(c.y) + dy) as u16)
                .unwrap();
            assert_eq!(u16::from(m.site_bits[tile]), c.owner & 7);
            assert_eq!(m.fertility[tile] & 8, 0);
            tiles += 1;
        }
    }
    assert_eq!(tiles, 11 * 21);
    let stray = (0..m.terrain.len())
        .filter(|&i| m.site_bits[i] != 0 && city_steps(&w, i) > 6)
        .count();
    assert_eq!(stray, 0, "nothing is claimed away from the cities");
}
