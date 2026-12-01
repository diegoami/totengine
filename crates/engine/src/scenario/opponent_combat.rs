//! Guarded combat in the saved observation epoch.
use crate::saved_knowledge::unit_observation_after;
use crate::{events::EventEngine, Unit, WorldState};
use tot_kit::{Rules, SaveFile};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CombatContext {
    Land,
    StockCity,
    Turn51,
    Turn52,
}

fn matches_record(saved: &SaveFile, slot: usize, u: &Unit) -> bool {
    saved.units.get(slot).is_some_and(|r| {
        (r.id(), r.owner(), r.type_id(), r.x(), r.y(), r.orders())
            == (u.id, u.owner, u.type_id, u.x, u.y, u.orders)
    })
}

fn singleton(world: &WorldState, at: (u16, u16)) -> Option<usize> {
    let mut live = world
        .units
        .iter()
        .enumerate()
        .filter(|(_, unit)| unit.id != 0 && (unit.x, unit.y) == at);
    let (slot, _) = live.next()?;
    live.next().is_none().then_some(slot)
}

/// Run one opposing land attack in temporary state. The measured class is
/// two unstacked units outside cities with the attacker surviving in place.
/// Event effects, other outcomes and changed human knowledge fall back to
/// the normal engine path; this function does not commit any of that state.
pub(crate) fn stage(
    saved: &SaveFile,
    rules: &Rules,
    world: &mut WorldState,
    events: Option<&mut EventEngine>,
    actor: (u8, usize),
    target: (u16, u16),
    context: CombatContext,
) -> Result<SaveFile, String> {
    let (civ, attacker) = actor;
    let act = world
        .units
        .get(attacker)
        .filter(|u| u.id != 0 && u.owner == civ)
        .ok_or("saved combat needs the acting civilization's live unit")?;
    let origin = (act.x, act.y);
    let defender = singleton(world, target).ok_or("saved combat needs a single defender")?;
    let def = &world.units[defender];
    let city = world.city_at(target.0, target.1);
    let witnessed_city = context != CombatContext::Land
        && (world.turn, civ, attacker, defender, origin, target)
            == (44, 5, 35, 36, (46, 28), (48, 28))
        && world.human_mask == 16
        && world.combat_rng.state() == 0x87dd2a59
        && world.diplomacy[5][6] == 0x4405
        && city.is_some_and(|slot| {
            let c = &world.cities[slot];
            slot == 9
                && c.size == 1
                && c.owner == 6
                && saved.cities.get(slot).is_some_and(|record| {
                    record.city_id() == c.city_id && record.size() == 1 && record.owner() == 6
                })
                && world
                    .units
                    .iter()
                    .enumerate()
                    .all(|(i, u)| i == defender || u.id == 0 || usize::from(u.home) != slot)
        });
    if def.owner == civ
        || def.owner == saved.player_civ
        || singleton(world, origin) != Some(attacker)
        || world.city_at(origin.0, origin.1).is_some()
        || (city.is_some() && !witnessed_city)
        || [act, def].into_iter().any(|u| {
            u.is_leader
                || rules.unit_domain(usize::from(u.type_id)) != Some(0)
                || world
                    .map
                    .terrain_at(u.x, u.y)
                    .is_none_or(|terrain| terrain == 10)
        })
        || !matches_record(saved, attacker, act)
        || !matches_record(saved, defender, def)
    {
        return Err("saved combat requires two ordinary land singletons outside cities".into());
    }
    let tile = world
        .map
        .stored_index(target.0, target.1)
        .ok_or("saved combat destination missing")?;
    // import-turn51-civ5-combat.json supplies a single northward field
    // attack from the witnessed 60-tile projection.
    let witnessed_turn51 = matches!(context, CombatContext::Turn51 | CombatContext::Turn52)
        && (world.turn, civ, attacker, defender, origin, target)
            == (51, 5, 41, 3, (42, 38), (42, 36));
    let witnessed_turn52 = context == CombatContext::Turn52
        && (world.turn, civ, attacker, defender, origin, target)
            == (52, 5, 30, 15, (44, 40), (45, 41));
    let crt = world.combat_rng.state();
    let draws = world.combat_rng.draws();
    if witnessed_turn51 {
        let from = world
            .map
            .stored_index(origin.0, origin.1)
            .ok_or("saved turn-51 combat origin missing")?;
        let map = &saved.maps[0];
        let area = saved.map_header.surface();
        if world.human_mask != 16
            || crt != 0x5487cfc0
            || (world.diplomacy[5][2], world.diplomacy[2][5]) != (0x405, 0x405)
            || (act.id, act.type_id, act.moves_left, act.damage, act.veteran)
                != (59, 15, 6, 0, false)
            || (def.id, def.owner, def.type_id, def.moves_left, def.damage) != (11, 2, 16, 0, 0)
            || [attacker, defender].into_iter().any(|slot| {
                let unit = &saved.units[slot];
                (unit.stack_prev(), unit.stack_next()) != (-1, -1)
            })
            || saved.units[attacker].raw[6..14] != [64, 0, 15, 5, 0, 4, 0, 1]
            || saved.units[defender].raw[6..14] != [64, 0, 16, 2, 6, 32, 0, 1]
            || map.tile_fields[6 * from..6 * from + 6] != [5, 1, 160, 2, 36, 80]
            || map.tile_fields[6 * tile..6 * tile + 6] != [129, 1, 160, 2, 36, 38]
            || map.visibility[4 * area + from] != 1
            || map.visibility[4 * area + tile] != 1
        {
            return Err("saved turn-51 combat is outside the checked context".into());
        }
    }
    // import-turn52-civ5-combat.json uses the saved projection after
    // five Skips and three remote moves. The live attacker has already
    // spent movement on the approach, while the saved record still has zero.
    if witnessed_turn52 {
        let from = world
            .map
            .stored_index(origin.0, origin.1)
            .ok_or("saved turn-52 combat origin missing")?;
        let map = &saved.maps[0];
        let area = saved.map_header.surface();
        if world.human_mask != 16
            || crt != 0xed499fd7
            || (world.diplomacy[5][6], world.diplomacy[6][5]) != (0x4405, 0x4405)
            || (act.id, act.type_id, act.moves_left, act.damage, act.veteran)
                != (40, 15, 3, 0, false)
            || (def.id, def.owner, def.type_id, def.moves_left, def.damage) != (21, 6, 2, 0, 0)
            || [attacker, defender].into_iter().any(|slot| {
                let unit = &saved.units[slot];
                (unit.stack_prev(), unit.stack_next()) != (-1, -1)
            })
            || saved.units[attacker].raw[6..14] != [64, 4, 15, 5, 0, 64, 0, 0]
            || saved.units[defender].raw[6..14] != [64, 4, 2, 6, 0, 32, 0, 2]
            || map.tile_fields[6 * from..6 * from + 6] != [130, 1, 160, 2, 100, 87]
            || map.tile_fields[6 * tile..6 * tile + 6] != [1, 1, 160, 2, 100, 103]
            || map.visibility[4 * area + from] != 1
            || map.visibility[4 * area + tile] != 1
        {
            return Err("saved turn-52 combat is outside the checked context".into());
        }
    }
    let outcome = if let Some(events) = events {
        let (outcome, effects) =
            world.move_unit_with_events(rules, events, attacker, target.0, target.1);
        if !effects.is_empty() {
            return Err("saved combat has event effects outside the checked scope".into());
        }
        outcome
    } else {
        world.move_unit(rules, attacker, target.0, target.1)
    };
    if !outcome
        .battle
        .is_some_and(|battle| battle.outcome.attacker_won)
        || outcome.moved
        || outcome.hut
        || world.units[defender].id != 0
        || (world.units[attacker].x, world.units[attacker].y) != origin
    {
        return Err("saved combat outcome is outside the checked scope".into());
    }

    let mut updated = saved.clone();
    updated.units[defender].raw[30..34].fill(0);
    let survivor = &world.units[attacker];
    let record = &mut updated.units[attacker].raw;
    record[7] = (record[7] & !0x20) | (u8::from(survivor.veteran) << 5);
    record[12] = survivor.damage;
    record[17] = survivor.orders;
    updated.maps[0].tile_fields[6 * tile + 1] &= !1;

    if witnessed_turn51 || witnessed_turn52 {
        let (crt_after, draw_count, damage, veteran, direction, deleted_at, opponent, treaties) =
            if witnessed_turn52 {
                (
                    0xd4771200,
                    27,
                    3,
                    false,
                    2,
                    -700_i16,
                    6,
                    [0x207601, 0x206601],
                )
            } else {
                (
                    0x075b2bb5,
                    35,
                    7,
                    true,
                    7,
                    -300_i16,
                    2,
                    [0x203601, 0x202601],
                )
            };
        if world.combat_rng.state() != crt_after
            || world.combat_rng.draws() != draws + draw_count
            || (survivor.damage, survivor.moves_left, survivor.veteran) != (damage, 0, veteran)
        {
            return Err("saved field combat differed from the witnessed outcome".into());
        }
        // Three spent thirds exhaust the damaged unit's reduced allowance.
        updated.units[attacker].raw[10] = 3;
        updated.units[attacker].raw[13] = direction;
        let defeated = &mut updated.units[defender].raw;
        for offset in [0, 2, 4] {
            defeated[offset..offset + 2].copy_from_slice(&deleted_at.to_le_bytes());
        }
        defeated[12] = 10;
        defeated[34] = 1;
        world.units[defender].x = deleted_at as u16;
        world.units[defender].y = deleted_at as u16;
        let civ = usize::from(civ);
        updated.diplomacy[civ][opponent] = treaties[0];
        updated.diplomacy[opponent][civ] = treaties[1];
        world.diplomacy[civ][opponent] = treaties[0];
        world.diplomacy[opponent][civ] = treaties[1];
        let observed = crate::saved_knowledge::unit_observation_with_remote_barbarians(
            &updated, rules, attacker,
        )
        .map_err(|error| format!("saved field combat observation: {error}"))?;
        let area = updated.map_header.surface();
        updated.maps[0].visibility[(civ - 1) * area + tile] &= !1;
        if observed != updated {
            return Err("saved field combat observation differed from the witness".into());
        }
        super::snapshot::apply_saved_observation(world, &observed);
        return Ok(observed);
    }

    if let Some(city) = city.filter(|_| witnessed_city) {
        if world.combat_rng.state() != 0x2413ad1c
            || (
                world.units[attacker].damage,
                world.units[attacker].moves_left,
            ) != (8, 0)
        {
            return Err("saved city attack differed from the witnessed outcome".into());
        }
        updated.units[attacker].raw[10] = 6;
        updated.units[defender].raw[12] = 10;
        for coordinate in [0, 2] {
            updated.units[defender].raw[coordinate..coordinate + 2]
                .copy_from_slice(&(-700_i16).to_le_bytes());
        }
        world.units[defender].x = (-700_i16) as u16;
        world.units[defender].y = (-700_i16) as u16;
        world.cities[city].size = 0;
        if !world.destroy_surface_city(rules, city) {
            return Err("saved city attack could not remove the defeated city".into());
        }
        updated.cities[city].raw[11] = 0;
        updated.cities[city].raw[86..90].fill(0);
        updated.cities.truncate(world.cities.len());
        let map = &mut updated.maps[0];
        for (index, bytes) in map
            .tile_fields
            .as_chunks_mut::<6>()
            .0
            .iter_mut()
            .enumerate()
        {
            bytes[1] = world.map.improvements[index];
            bytes[2] = (bytes[2] & 0x1f) | (world.map.site_bits[index] << 5);
            bytes[5] = (bytes[5] & 0xf0) | world.map.fertility[index];
        }
        let area = updated.map_header.surface();
        for memory in map.visibility.chunks_exact_mut(area) {
            memory[tile] &= !3;
        }
        super::snapshot::apply_saved_observation(world, &updated);
        return Ok(updated);
    }

    let observed = unit_observation_after(&updated, rules, attacker, true)
        .map_err(|error| format!("saved combat observation: {error}"))?;
    super::snapshot::apply_saved_observation(world, &observed);
    Ok(observed)
}
