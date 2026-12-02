//! Map and hidden-city transitions for the checked Original founding callbacks.
use crate::WorldState;
use tot_kit::{CityRecord, Rules, SaveFile};

type Offset = (i16, i16);

const SITE_OFFSETS: [Offset; 17] = [
    (2, -2),
    (-3, -1),
    (-1, -1),
    (1, -1),
    (3, -1),
    (-2, 0),
    (0, 0),
    (2, 0),
    (-3, 1),
    (-1, 1),
    (1, 1),
    (3, 1),
    (-2, 2),
    (0, 2),
    (2, 2),
    (-1, 3),
    (1, 3),
];

struct FoundingCase {
    city: usize,
    site: (u16, u16),
    tile_fields: [u8; 6],
    orders: u8,
    starting_cities: i16,
    deleted_at: i16,
    extra_site_offsets: &'static [Offset],
    fertility_offsets: &'static [Offset],
}

pub(crate) struct FoundingScope {
    pub latest_turn: i16,
    pub turn54_civ5: bool,
    pub turn59_civ6: bool,
}

pub(crate) fn stage(
    saved: &SaveFile,
    rules: &Rules,
    world: &mut WorldState,
    civ: u8,
    unit: usize,
    scope: FoundingScope,
) -> Option<(SaveFile, usize, usize)> {
    let case = match (world.turn, civ, unit, world.combat_rng.state()) {
        (47, 5, 2, 0x3b0ca297) => FoundingCase {
            city: 9,
            site: (44, 42),
            tile_fields: [130, 1, 0, 2, 36, 87],
            orders: 5,
            starting_cities: 2,
            deleted_at: -600,
            extra_site_offsets: &[],
            fertility_offsets: &[(3, -1), (2, 0), (0, 2), (0, 4)],
        },
        (47, 6, 37, 0x3b0ca297) => FoundingCase {
            city: 10,
            site: (27, 17),
            tile_fields: [2, 1, 0, 2, 64, 107],
            orders: 12,
            starting_cities: 2,
            deleted_at: -700,
            extra_site_offsets: &[(-1, -3), (1, -3), (-2, -2), (0, -2)],
            fertility_offsets: &[(-2, -4), (-3, -1), (-1, -1), (0, 0), (-3, 1), (-1, 5)],
        },
        // The measured turn-50 founding: civ 2's settler at (66, 36)
        // founds the civilization's third city inside its own territory.
        (50, 2, 0, 0xb404d22d) => FoundingCase {
            city: 11,
            site: (66, 36),
            tile_fields: [2, 1, 0, 2, 4, 45],
            orders: 7,
            starting_cities: 2,
            deleted_at: -300,
            extra_site_offsets: &[(0, -3), (0, -2)],
            fertility_offsets: &[
                (-2, 3),
                (0, -1),
                (0, 0),
                (0, 2),
                (0, 3),
                (0, 4),
                (0, 5),
                (2, -2),
                (2, 3),
                (2, 4),
            ],
        },
        // import-turn51-civ7-founding.json supplies this hidden city site
        // from the actual replay after the measured civ-5 attack.
        (51, 7, 4, 0x075b2bb5) if scope.latest_turn >= 51 => FoundingCase {
            city: 12,
            site: (16, 46),
            tile_fields: [2, 1, 0, 2, 128, 125],
            orders: 6,
            starting_cities: 2,
            deleted_at: -800,
            extra_site_offsets: &[(1, -3), (0, -2)],
            fertility_offsets: &[(5, -1), (0, 0), (2, 0), (4, 0), (3, 1), (2, 2)],
        },
        // The measured turn-52 civ-6 founding after the field attack.
        (52, 6, 14, 0xd4771200) if scope.latest_turn >= 52 => FoundingCase {
            city: 13,
            site: (26, 22),
            tile_fields: [2, 1, 0, 2, 64, 100],
            orders: 255,
            starting_cities: 3,
            deleted_at: -700,
            extra_site_offsets: &[(-2, -2)],
            fertility_offsets: &[(-4, 0), (3, 1), (2, 2), (1, 5)],
        },
        // import-turn54-civ2-founding.json supplies the northern hidden city.
        (54, 2, 39, 0xfff93677) if scope.latest_turn >= 54 => FoundingCase {
            city: 14,
            site: (58, 32),
            tile_fields: [2, 1, 0, 2, 4, 37],
            orders: 255,
            starting_cities: 3,
            deleted_at: -300,
            extra_site_offsets: &[(-1, -3), (1, -3), (-2, -2), (0, -2)],
            fertility_offsets: &[(-3, 1), (1, 3)],
        },
        // import-turn54-civ5-founding.json records the hidden city after End Turn.
        (54, 5, 32, 0xfff93677) if scope.turn54_civ5 => FoundingCase {
            city: 15,
            site: (33, 47),
            tile_fields: [2, 1, 0, 2, 32, 89],
            orders: 12,
            starting_cities: 3,
            deleted_at: -600,
            extra_site_offsets: &[(-1, -3), (1, -3), (-2, -2), (0, -2)],
            fertility_offsets: &[(-1, -1), (3, -1), (0, 0)],
        },
        // import-turn57-civ7-founding.json records the fourth civ-7 city.
        (57, 7, 40, 0x792c6113) if scope.latest_turn >= 57 => FoundingCase {
            city: 16,
            site: (22, 48),
            tile_fields: [2, 1, 0, 2, 160, 121],
            orders: 255,
            starting_cities: 3,
            deleted_at: -800,
            extra_site_offsets: &[(-1, -3), (1, -3), (-2, -2), (0, -2)],
            fertility_offsets: &[(1, -5), (0, -2), (0, 0)],
        },
        // import-turn59-civ2-founding.json records the fifth civ-2 city.
        (59, 2, 39, 0xdc9d6c79) if scope.latest_turn >= 59 => FoundingCase {
            city: 17,
            site: (62, 36),
            tile_fields: [8, 1, 0, 2, 4, 32],
            orders: 255,
            starting_cities: 4,
            deleted_at: -300,
            extra_site_offsets: &[],
            fertility_offsets: &[],
        },
        // import-turn59-civ6-founding.json records the fifth civ-6 city.
        (59, 6, 3, 0x80897d58) if scope.turn59_civ6 => FoundingCase {
            city: 18,
            site: (21, 11),
            tile_fields: [130, 1, 0, 2, 64, 102],
            orders: 255,
            starting_cities: 4,
            deleted_at: -700,
            extra_site_offsets: &[(1, -3)],
            fertility_offsets: &[],
        },
        // import-turn61-civ5-founding.json records the fifth civ-5 city.
        (61, 5, 0, 0x4b4284f6) if scope.latest_turn >= 61 => FoundingCase {
            city: 19,
            site: (44, 32),
            tile_fields: [2, 1, 0, 2, 36, 82],
            orders: 255,
            starting_cities: 4,
            deleted_at: -600,
            extra_site_offsets: &[(-1, -3), (1, -3), (-2, -2), (0, -2)],
            fertility_offsets: &[
                (-1, -5),
                (1, -5),
                (0, -4),
                (2, -4),
                (-1, -3),
                (1, -3),
                (3, -3),
                (2, -2),
                (4, -2),
                (-5, -1),
                (3, -1),
                (5, -1),
                (2, 0),
                (3, 1),
            ],
        },
        // import-turn63-civ6-founding.json records the sixth civ-6 city.
        (63, 6, 40, 0x62b6c5e4) if scope.latest_turn >= 63 => FoundingCase {
            city: 20,
            site: (38, 12),
            tile_fields: [2, 1, 0, 2, 64, 110],
            orders: 255,
            starting_cities: 5,
            deleted_at: -700,
            extra_site_offsets: &[(-1, -3), (1, -3), (-2, -2), (0, -2)],
            fertility_offsets: &[
                (0, -2),
                (4, -2),
                (0, 0),
                (2, 0),
                (-3, 1),
                (-2, 2),
                (2, 2),
                (-3, 3),
                (-1, 3),
                (1, 3),
                (3, 3),
                (-2, 4),
                (0, 4),
                (-1, 5),
                (1, 5),
            ],
        },
        _ => return None,
    };
    if saved.cities.len() != case.city
        || world.available_city_slot() != Some(case.city)
        || world.city_counts[usize::from(civ)] != case.starting_cities
    {
        return None;
    }
    let founder = world.units.get(unit)?;
    let raw = saved.units.get(unit)?;
    let tile = world.map.stored_index(case.site.0, case.site.1)?;
    let turn51 = world.turn == 51;
    let turn52 = world.turn == 52;
    let turn54 = world.turn == 54;
    let turn57 = world.turn == 57;
    let turn59 = world.turn == 59;
    let turn61 = world.turn == 61;
    let turn63 = world.turn == 63;
    if turn54 || turn59 || turn61 || turn63 {
        let expected = match (world.turn, civ) {
            (54, 2) => (57, [0, 0, 0, 2, 0, 0, 0, 0]),
            (54, 5) => (46, [64, 8, 0, 5, 0, 0, 0, 5]),
            (59, 2) => (67, [0, 0, 0, 2, 0, 0, 0, 0]),
            (59, 6) => (62, [0, 0, 0, 6, 0, 0, 0, 0]),
            (61, 5) => (61, [0, 0, 0, 5, 0, 0, 0, 0]),
            (63, 6) => (70, [0, 0, 0, 6, 0, 0, 0, 0]),
            _ => return None,
        };
        if (founder.id, &raw.raw[6..14]) != (expected.0, expected.1.as_slice()) {
            return None;
        }
    }
    if (founder.x, founder.y) != case.site
        || (
            founder.owner,
            founder.type_id,
            founder.moves_left,
            founder.orders,
        ) != (civ, 0, 3, case.orders)
        || founder.id == 0
        || raw.id() != founder.id
        || turn51 && (founder.id != 5 || raw.raw[6..14] != [0, 2, 0, 7, 0, 0, 0, 1])
        || turn52
            && (founder.id != 20
                || raw.raw[6..14] != [192, 10, 0, 6, 0, 0, 0, 1]
                || saved.maps[0].tile_fields[4886] != 192)
        || turn57 && (founder.id != 58 || raw.raw[6..14] != [0, 0, 0, 7, 0, 0, 0, 0])
        || (raw.x(), raw.y(), raw.owner(), raw.type_id(), raw.orders())
            != (case.site.0, case.site.1, civ, 0, case.orders)
        || (raw.map_id(), raw.stack_prev(), raw.stack_next()) != (0, -1, -1)
        || saved.maps[0].tile_fields.get(6 * tile..6 * tile + 6)? != case.tile_fields
        || world
            .units
            .iter()
            .enumerate()
            .any(|(slot, u)| slot != unit && u.id != 0 && (u.x, u.y) == case.site)
    {
        return None;
    }

    let mut updated = saved.clone();
    let owner = world.map.owner[tile];
    let city = world.found_city(rules, unit).ok()?;
    world.map.owner[tile] = owner;
    let founded = &world.cities[city];
    if city != case.city || (founded.known_to, founded.known_sizes) != (0, [0; 8]) {
        return None;
    }
    // Store the engine's city identity, label and production behind the fog.
    let label = founded.name.as_bytes();
    if !label.is_ascii() || label.len() >= 16 {
        return None;
    }
    let mut record = CityRecord { raw: [0; 92] };
    record.raw[0..2].copy_from_slice(&case.site.0.to_le_bytes());
    record.raw[2..4].copy_from_slice(&case.site.1.to_le_bytes());
    record.raw[6..10].copy_from_slice(&founded.flags.to_le_bytes());
    record.raw[10..12].copy_from_slice(&((founded.owner & 15) | (founded.size << 8)).to_le_bytes());
    record.raw[12] = founded.original_owner;
    record.raw[34..34 + label.len()].copy_from_slice(label);
    record.raw[50..54].copy_from_slice(&founded.worked.to_le_bytes());
    record.raw[59] = founded.building as u8;
    record.raw[86..90].copy_from_slice(&founded.city_id.to_le_bytes());
    updated.cities.push(record);
    updated.city_counts[usize::from(civ)] = world.city_counts[usize::from(civ)];

    let deleted = case.deleted_at.to_le_bytes();
    updated.units[unit].raw[0..2].copy_from_slice(&deleted);
    updated.units[unit].raw[2..4].copy_from_slice(&deleted);
    if turn51 || turn52 || turn54 || turn57 || turn59 || turn61 || turn63 {
        updated.units[unit].raw[4..6].copy_from_slice(&deleted);
    }
    updated.units[unit].raw[30..34].fill(0);
    world.units[unit].x = u16::from_le_bytes(deleted);
    world.units[unit].y = u16::from_le_bytes(deleted);

    let area = updated.map_header.surface();
    let map = &mut updated.maps[0];
    map.tile_fields[6 * tile + 1] = 2;
    for memory in map.visibility.chunks_exact_mut(area) {
        memory[tile] = (memory[tile] & !3) | 2;
    }
    let index = |map: &crate::MapState, (dx, dy)| {
        map.stored_index(
            case.site.0.checked_add_signed(dx)?,
            case.site.1.checked_add_signed(dy)?,
        )
    };
    // The native callbacks clip their site writes at the south edge.
    for &offset in SITE_OFFSETS.iter().chain(case.extra_site_offsets) {
        let Some(i) = index(&world.map, offset) else {
            continue;
        };
        map.tile_fields[6 * i + 2] = (map.tile_fields[6 * i + 2] & 31) | (civ << 5);
        world.map.site_bits[i] = civ;
    }
    for &offset in case.fertility_offsets {
        let i = index(&world.map, offset)?;
        map.tile_fields[6 * i + 5] &= !8;
        world.map.fertility[i] &= !8;
    }
    super::snapshot::apply_saved_observation(world, &updated);
    Some((updated, city, tile))
}
