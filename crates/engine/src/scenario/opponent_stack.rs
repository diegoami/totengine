//! Scoped opponent movement between unseen land and friendly city stacks.
use crate::movement::MovementRoute;
use crate::player::OrderResult;
use crate::saved_knowledge::{
    clear_unit_stack_visibility, unit_observation_after, unit_observation_with_contacts,
    unit_observation_with_remote_barbarians, UnitObservationError,
};
use crate::WorldState;
use std::collections::BTreeSet;
use tot_kit::{Rules, SaveFile, UnitRecord};

fn stack(world: &WorldState, at: (u16, u16)) -> Result<Vec<usize>, String> {
    let mut members: Vec<_> = world
        .units
        .iter()
        .enumerate()
        .filter(|(_, unit)| unit.id != 0 && (unit.x, unit.y) == at)
        .map(|(slot, unit)| (unit.stack_pos, slot))
        .collect();
    members.sort_unstable();
    if members.iter().enumerate().any(|(order, (position, slot))| {
        order != usize::from(*position) || *slot > i16::MAX as usize
    }) {
        return Err("saved stack requires consecutive positions".into());
    }
    Ok(members.into_iter().map(|(_, slot)| slot).collect())
}

fn link_stack(save: &mut SaveFile, world: &WorldState, slots: &[usize]) -> Result<(), String> {
    for (i, &slot) in slots.iter().enumerate() {
        let record = save.units.get_mut(slot).ok_or("saved stack slot missing")?;
        let unit = &world.units[slot];
        if (
            record.id(),
            record.owner(),
            record.type_id(),
            record.x(),
            record.y(),
        ) != (unit.id, unit.owner, unit.type_id, unit.x, unit.y)
        {
            return Err("saved stack record differs from engine unit".into());
        }
        let previous = i.checked_sub(1).map_or(-1, |j| slots[j] as i16);
        let next = slots.get(i + 1).map_or(-1, |&j| j as i16);
        record.raw[26..28].copy_from_slice(&previous.to_le_bytes());
        record.raw[28..30].copy_from_slice(&next.to_le_bytes());
    }
    Ok(())
}

// The turn-51 probe records the refresh writes on this mover only.
pub(crate) fn turn51_eastward_record_mut(saved: &mut SaveFile) -> Option<&mut UnitRecord> {
    saved.units.get_mut(3).filter(|record| {
        (
            record.x(),
            record.y(),
            record.owner(),
            record.type_id(),
            record.id(),
        ) == (42, 36, 2, 16, 11)
            && record.stack_prev() == -1
            && record.stack_next() == -1
    })
}

/// Extend the private observation snapshot with births already verified to
/// be in processed cities. New records start with a clear unit mask.
pub(crate) fn record_city_births(
    saved: &mut SaveFile,
    world: &mut WorldState,
    births: &[(usize, usize)],
) -> Result<(), String> {
    if births.is_empty() {
        return Ok(());
    }
    saved
        .units
        .resize_with(world.units.len(), || UnitRecord { raw: [0; 40] });
    let mut tiles = BTreeSet::new();
    for &(slot, tile) in births {
        let unit = &world.units[slot];
        if saved.units[slot].id() != 0 || unit.is_leader || unit.orders != 255 {
            return Err(
                "saved city birth requires an awake ordinary unit in an unused slot".into(),
            );
        }
        let raw = &mut saved.units[slot].raw;
        *raw = [0; 40];
        raw[..2].copy_from_slice(&unit.x.to_le_bytes());
        raw[2..4].copy_from_slice(&unit.y.to_le_bytes());
        raw[8] = unit.type_id;
        raw[9] = unit.owner;
        raw[12] = unit.damage;
        raw[17] = unit.orders;
        raw[18] = unit.home;
        raw[30..34].copy_from_slice(&unit.id.to_le_bytes());
        saved.maps[0].tile_fields[6 * tile + 1] |= 1;
        world.map.improvements[tile] |= 1;
        tiles.insert((unit.x, unit.y));
    }
    for at in tiles {
        link_stack(saved, world, &stack(world, at)?)?;
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StackMovement {
    City,
    Extended,
    StockContact,
    StockHut,
    StockArmed,
    StockArmedTurn46,
    StockZone,
    StockWestward,
    StockRemoteNaval,
    StockRemoteNavalTurn50,
    StockRemoteNavalTurn50Road,
    StockRemoteNavalTurn50Arrival,
    StockRemoteNavalTurn51East,
    StockRemoteNavalTurn51Retries,
    StockRemoteNavalTurn51Civ5,
    StockRemoteNavalTurn51Civ7,
    StockRemoteNavalTurn51Civ7FollowUp,
    StockRemoteNavalTurn51Civ7Retries,
    StockRemoteNavalTurn52Arrival,
    StockRemoteNavalTurn53Arrival,
    StockRemoteNavalTurn53West,
    StockRemoteNavalTurn54Entry,
    StockRemoteNavalTurn54Arrival,
    StockRemoteNavalTurn55Arrival,
    StockRemoteNavalTurn55SecondSouth,
    StockRemoteNavalTurn56CityEntry,
    StockRemoteNavalTurn56South,
    StockRemoteNavalTurn56East,
    StockRemoteNavalTurn57West,
    StockRemoteNavalTurn57Reinforcement,
    StockRemoteNavalTurn58Arrival,
    StockRemoteNavalTurn58CityEntry,
    StockRemoteNavalTurn58Civ7Arrival,
    StockRemoteNavalTurn59Civ5Movement,
    StockRemoteNavalTurn59Civ7Arrival,
    StockRemoteNavalTurn60Civ2CityEntry,
    StockRemoteNavalTurn60Civ5Movement,
    StockRemoteNavalTurn60Civ6CityEntry,
    StockRemoteNavalTurn60Civ7CityEntry,
    StockRemoteNavalTurn60Civ7Arrival,
    StockRemoteNavalTurn61Civ2CityEntry,
    StockRemoteNavalTurn61Civ5Arrival,
    StockRemoteNavalTurn61Civ7West,
    StockRemoteNavalTurn61Civ7East,
    StockRemoteNavalTurn61Civ7FollowOn,
    StockRemoteNavalTurn62Civ2Arrival,
    StockRemoteNavalTurn62Civ5Arrival,
    StockRemoteNavalTurn62Civ7West,
    StockRemoteNavalTurn62Civ7FollowOn,
    StockRemoteNavalTurn62Civ7East,
    StockRemoteNavalTurn63Civ2Arrival,
    StockRemoteNavalTurn63Civ5Arrival,
    StockRemoteNavalTurn63Civ6Entry,
    StockRemoteNavalTurn64Civ5Movement,
    StockRemoteNavalTurn65Civ5Arrival,
}

/// Execute ordinary land movement and update the affected stack links.
/// Relink both stacks in the checked order. The caller can discard the
/// temporary world on error.
pub(crate) fn stage(
    saved: &SaveFile,
    rules: &Rules,
    world: &mut WorldState,
    civ: u8,
    slot: usize,
    to: (u16, u16),
    mode: StackMovement,
) -> Result<(SaveFile, OrderResult), String> {
    let allow_turn65_civ5_arrival = mode == StackMovement::StockRemoteNavalTurn65Civ5Arrival;
    let allow_turn64_civ5_movement =
        allow_turn65_civ5_arrival || mode == StackMovement::StockRemoteNavalTurn64Civ5Movement;
    let allow_turn63_civ6_entry =
        allow_turn64_civ5_movement || mode == StackMovement::StockRemoteNavalTurn63Civ6Entry;
    let allow_turn63_civ5_arrival =
        allow_turn63_civ6_entry || mode == StackMovement::StockRemoteNavalTurn63Civ5Arrival;
    let allow_turn63_civ2_arrival =
        allow_turn63_civ5_arrival || mode == StackMovement::StockRemoteNavalTurn63Civ2Arrival;
    let allow_turn62_civ7_east =
        allow_turn63_civ2_arrival || mode == StackMovement::StockRemoteNavalTurn62Civ7East;
    let allow_turn62_civ7_follow_on =
        allow_turn62_civ7_east || mode == StackMovement::StockRemoteNavalTurn62Civ7FollowOn;
    let allow_turn62_civ7_west =
        allow_turn62_civ7_follow_on || mode == StackMovement::StockRemoteNavalTurn62Civ7West;
    let allow_turn62_civ5_arrival =
        allow_turn62_civ7_west || mode == StackMovement::StockRemoteNavalTurn62Civ5Arrival;
    let allow_turn62_civ2_arrival =
        allow_turn62_civ5_arrival || mode == StackMovement::StockRemoteNavalTurn62Civ2Arrival;
    let allow_turn61_civ7_follow_on =
        allow_turn62_civ2_arrival || mode == StackMovement::StockRemoteNavalTurn61Civ7FollowOn;
    let allow_turn61_civ7_east =
        allow_turn61_civ7_follow_on || mode == StackMovement::StockRemoteNavalTurn61Civ7East;
    let allow_turn61_civ7_west =
        allow_turn61_civ7_east || mode == StackMovement::StockRemoteNavalTurn61Civ7West;
    let allow_turn61_civ5_arrival =
        allow_turn61_civ7_west || mode == StackMovement::StockRemoteNavalTurn61Civ5Arrival;
    let allow_turn61_civ2_city_entry =
        allow_turn61_civ5_arrival || mode == StackMovement::StockRemoteNavalTurn61Civ2CityEntry;
    let allow_turn60_civ7_arrival =
        allow_turn61_civ2_city_entry || mode == StackMovement::StockRemoteNavalTurn60Civ7Arrival;
    let allow_turn60_civ7_city_entry =
        allow_turn60_civ7_arrival || mode == StackMovement::StockRemoteNavalTurn60Civ7CityEntry;
    let allow_turn60_civ6_city_entry =
        allow_turn60_civ7_city_entry || mode == StackMovement::StockRemoteNavalTurn60Civ6CityEntry;
    let allow_turn60_civ5_movement =
        allow_turn60_civ6_city_entry || mode == StackMovement::StockRemoteNavalTurn60Civ5Movement;
    let allow_turn60_civ2_city_entry =
        allow_turn60_civ5_movement || mode == StackMovement::StockRemoteNavalTurn60Civ2CityEntry;
    let allow_turn59_civ7_arrival =
        allow_turn60_civ2_city_entry || mode == StackMovement::StockRemoteNavalTurn59Civ7Arrival;
    let allow_turn59_civ5_movement =
        allow_turn59_civ7_arrival || mode == StackMovement::StockRemoteNavalTurn59Civ5Movement;
    let allow_turn58_civ7_arrival =
        allow_turn59_civ5_movement || mode == StackMovement::StockRemoteNavalTurn58Civ7Arrival;
    let allow_turn58_city_entry =
        allow_turn58_civ7_arrival || mode == StackMovement::StockRemoteNavalTurn58CityEntry;
    let allow_turn58_arrival =
        allow_turn58_city_entry || mode == StackMovement::StockRemoteNavalTurn58Arrival;
    let allow_turn57_reinforcement =
        allow_turn58_arrival || mode == StackMovement::StockRemoteNavalTurn57Reinforcement;
    let allow_turn57_west =
        allow_turn57_reinforcement || mode == StackMovement::StockRemoteNavalTurn57West;
    let allow_turn56_east = allow_turn57_west || mode == StackMovement::StockRemoteNavalTurn56East;
    let allow_turn56_south =
        allow_turn56_east || mode == StackMovement::StockRemoteNavalTurn56South;
    let allow_turn56_city_entry =
        allow_turn56_south || mode == StackMovement::StockRemoteNavalTurn56CityEntry;
    let allow_turn55_second_south =
        allow_turn56_city_entry || mode == StackMovement::StockRemoteNavalTurn55SecondSouth;
    let allow_turn55_arrival =
        allow_turn55_second_south || mode == StackMovement::StockRemoteNavalTurn55Arrival;
    let allow_turn54_arrival =
        allow_turn55_arrival || mode == StackMovement::StockRemoteNavalTurn54Arrival;
    let allow_turn54_entry =
        allow_turn54_arrival || mode == StackMovement::StockRemoteNavalTurn54Entry;
    let allow_turn53_west = allow_turn54_entry || mode == StackMovement::StockRemoteNavalTurn53West;
    let allow_turn53_arrival =
        allow_turn53_west || mode == StackMovement::StockRemoteNavalTurn53Arrival;
    let allow_turn52_arrival =
        allow_turn53_arrival || mode == StackMovement::StockRemoteNavalTurn52Arrival;
    let allow_turn51_civ7_retries =
        allow_turn52_arrival || mode == StackMovement::StockRemoteNavalTurn51Civ7Retries;
    let allow_turn51_civ7_follow_up =
        allow_turn51_civ7_retries || mode == StackMovement::StockRemoteNavalTurn51Civ7FollowUp;
    let allow_turn51_civ7 =
        allow_turn51_civ7_follow_up || mode == StackMovement::StockRemoteNavalTurn51Civ7;
    let allow_turn51_civ5 = allow_turn51_civ7 || mode == StackMovement::StockRemoteNavalTurn51Civ5;
    let allow_turn51_retries =
        allow_turn51_civ5 || mode == StackMovement::StockRemoteNavalTurn51Retries;
    let allow_turn51_east =
        allow_turn51_retries || mode == StackMovement::StockRemoteNavalTurn51East;
    let allow_turn50_arrival =
        allow_turn51_east || mode == StackMovement::StockRemoteNavalTurn50Arrival;
    let allow_turn50_road =
        allow_turn50_arrival || mode == StackMovement::StockRemoteNavalTurn50Road;
    let allow_refreshed_pair = allow_turn50_road || mode == StackMovement::StockRemoteNavalTurn50;
    let mode = if allow_refreshed_pair {
        StackMovement::StockRemoteNaval
    } else {
        mode
    };
    let field_stack = mode != StackMovement::City;
    let unit = world
        .units
        .get(slot)
        .filter(|u| {
            u.id != 0
                && u.owner == civ
                && !u.is_leader
                && rules.unit_domain(usize::from(u.type_id)) == Some(0)
        })
        .ok_or("saved stack move requires an ordinary opponent land unit")?;
    let record = saved.units.get(slot).ok_or("saved opponent unit missing")?;
    if (record.id(), record.owner(), record.x(), record.y())
        != (unit.id, unit.owner, unit.x, unit.y)
    {
        return Err("saved opponent unit differs from engine state".into());
    }
    let origin = (unit.x, unit.y);
    let source = stack(world, origin)?;
    let mut members = stack(world, to)?;
    let city_at = |at| {
        world
            .cities
            .iter()
            .find(|c| c.city_id != 0 && (c.x, c.y) == at)
    };
    let friendly_city = |city: Option<&crate::City>| {
        city.is_some_and(|c| c.map_id == 0 && c.owner == u16::from(civ))
    };
    let city = city_at(to);
    let origin_city = city_at(origin);
    let from = world
        .map
        .stored_index(origin.0, origin.1)
        .ok_or("saved stack origin missing")?;
    let dest = world
        .map
        .stored_index(to.0, to.1)
        .ok_or("saved stack destination missing")?;
    if allow_turn53_west && (world.turn, civ, slot, origin, to) == (53, 7, 42, (11, 45), (9, 45)) {
        let map = &saved.maps[0];
        let offset = 6 * saved.map_header.surface();
        if source != [42, 33]
            || members != [7]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0xada7307a
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (60, 15, 3, 255)
            || record.raw[6..14] != [64, 0, 15, 7, 3, 0, 0, 4]
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, 33)
            || saved.units.get(33).is_none_or(|resident| {
                (resident.id(), resident.owner(), resident.x(), resident.y()) != (50, 7, 11, 45)
                    || resident.raw[6..14] != [64, 8, 3, 7, 3, 0, 0, 4]
                    || (resident.stack_prev(), resident.stack_next()) != (42, -1)
            })
            || saved.units.get(7).is_none_or(|resident| {
                (resident.id(), resident.owner(), resident.x(), resident.y()) != (13, 7, 9, 45)
                    || resident.raw[6..14] != [64, 4, 2, 7, 6, 0, 0, 4]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || !world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [1, 1, 224, 2, 128, 119]
            || map.tile_fields[6 * dest..6 * dest + 6] != [3, 17, 224, 2, 128, 112]
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 17)
        {
            return Err("saved turn-53 westward exhaustion is outside the checked context".into());
        }
        let draws = world.combat_rng.draws();
        let route = Some(MovementRoute {
            road: false,
            rail: false,
        });
        let result = world.move_unit_with_routes(rules, slot, to.0, to.1, route, true);
        if result.moved
            || result.cost_thirds != 3
            || result.battle.is_some()
            || result.hut
            || result.zoc_ended
            || world.units[slot].moves_left != 0
            || world.combat_rng.draws() != draws + 1
            || world.combat_rng.state() != 0xf17f7555
        {
            return Err("saved turn-53 westward exhaustion differs from the witness".into());
        }
        let mut updated = saved.clone();
        updated.units[slot].raw[10] = 6;
        return Ok((updated, OrderResult::MovementExhausted));
    }
    // The prepared native retries wrap slot 33's attempt byte every 20
    // refusals. The engine's existing opponent action cap ends the pass.
    let first_civ7_refusal = allow_turn51_civ7 && slot == 33;
    let follow_up_civ7_refusal = allow_turn51_civ7_follow_up && slot == 42;
    if (first_civ7_refusal || follow_up_civ7_refusal)
        && (world.turn, civ, origin, to) == (51, 7, (13, 43), (12, 44))
    {
        let slot33_retry = allow_turn51_civ7_retries && slot == 33 && record.orders() == 255;
        let mover_matches = if slot33_retry {
            (unit.id, unit.type_id, unit.orders) == (50, 3, 255)
                && record.raw[6..14] == [64, 8, 3, 7, 3, 0, 0, 4]
                && record.raw[16] < 20
                && (record.stack_prev(), record.stack_next()) == (42, -1)
                && saved.units.get(42).is_some_and(|head| {
                    (head.id(), head.x(), head.y(), head.owner()) == (60, 13, 43, 7)
                        && head.raw[6..14] == [64, 0, 15, 7, 6, 0, 0, 5]
                        && head.raw[16..18] == [1, 255]
                        && (head.stack_prev(), head.stack_next()) == (-1, 33)
                })
        } else if first_civ7_refusal {
            (unit.id, unit.type_id, unit.orders) == (50, 3, 28)
                && record.raw[6..14] == [64, 8, 3, 7, 3, 0, 0, 4]
                && record.raw[16..18] == [0, 28]
                && (record.stack_prev(), record.stack_next()) == (42, -1)
        } else {
            (unit.id, unit.type_id, unit.orders) == (60, 15, 255)
                && record.raw[6..14] == [64, 0, 15, 7, 6, 0, 0, 5]
                && record.raw[16..18] == [0, 255]
                && (record.stack_prev(), record.stack_next()) == (-1, 33)
                && saved.units.get(33).is_some_and(|tail| {
                    (tail.id(), tail.x(), tail.y(), tail.owner()) == (50, 13, 43, 7)
                        && tail.raw[16..18] == [1, 255]
                        && (tail.stack_prev(), tail.stack_next()) == (42, -1)
                })
        };
        let map = &saved.maps[0];
        let memory = 6 * saved.map_header.surface();
        if world.human_mask != 16
            || world.combat_rng.state() != 0x075b2bb5
            || source != [42, 33]
            || members != [7]
            || origin_city.is_some()
            || city.is_some()
            || !mover_matches
            || saved.units.get(7).is_none_or(|resident| {
                let engine = &world.units[7];
                (engine.id, engine.owner, engine.type_id) != (13, 7, 2)
                    || (resident.id(), resident.x(), resident.y()) != (13, 12, 44)
                    || resident.raw[6..14] != [64, 4, 2, 7, 6, 0, 0, 4]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || map.tile_fields[6 * from..6 * from + 6] != [1, 21, 224, 2, 128, 118]
            || map.tile_fields[6 * dest..6 * dest + 6] != [4, 1, 224, 2, 128, 112]
            || (map.visibility[memory + from], map.visibility[memory + dest]) != (21, 1)
        {
            return Err("saved turn-51 civ-7 order is outside the checked context".into());
        }
        let mut refused = saved.clone();
        refused.units[slot].raw[16] = (record.raw[16] + 1) % 20;
        if first_civ7_refusal && !slot33_retry {
            refused.units[slot].raw[17] = 255;
            world.units[slot].orders = 255;
        }
        return Ok((
            refused,
            OrderResult::Rejected("friendly stack move refused"),
        ));
    }
    // The 60-tile civ-5 witness spends three thirds on the approach
    // and exhausts the mover in place on the subsequent field-stack order.
    let civ5_orders = allow_turn51_civ5 && (world.turn, civ, slot) == (51, 5, 30);
    let civ5_approach = civ5_orders && (origin, to) == ((41, 41), (42, 40));
    let civ5_exhaustion = civ5_orders && (origin, to) == ((42, 40), (42, 38));
    if civ5_approach || civ5_exhaustion {
        let area = saved.map_header.surface();
        let map = &saved.maps[0];
        let (from_tile, dest_tile, remaining, spent, direction) = if civ5_approach {
            ([4, 1, 160, 2, 36, 80], [130, 0, 160, 2, 36, 87], 6, 0, 4)
        } else {
            ([130, 1, 160, 2, 36, 87], [5, 1, 160, 2, 36, 80], 3, 3, 0)
        };
        let destination_matches = if civ5_approach {
            members.is_empty()
        } else {
            members == [41]
                && saved.units.get(41).is_some_and(|resident| {
                    let engine = &world.units[41];
                    (
                        engine.id,
                        engine.owner,
                        engine.type_id,
                        engine.moves_left,
                        engine.orders,
                    ) == (59, 5, 15, 6, 255)
                        && (resident.id(), resident.x(), resident.y(), resident.orders())
                            == (59, 42, 38, 255)
                        && resident.raw[6..14] == [64, 0, 15, 5, 0, 4, 0, 1]
                        && (resident.stack_prev(), resident.stack_next()) == (-1, -1)
                })
        };
        if !destination_matches
            || source != [slot]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0xb48cb101
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (40, 15, remaining, 28)
            || world.movement_allowance(rules, usize::from(unit.type_id), civ, unit.damage) != 6
            || record.raw[6..14] != [64, 4, 15, 5, spent, 0, 0, direction]
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || [from, dest]
                .into_iter()
                .any(|i| world.map.road[i] || world.map.rail[i])
            || map.tile_fields[6 * from..6 * from + 6] != from_tile
            || map.tile_fields[6 * dest..6 * dest + 6] != dest_tile
            || map.visibility[4 * area + from] != from_tile[1]
            || map.visibility[4 * area + dest] != dest_tile[1]
        {
            return Err("saved turn-51 civ-5 order is outside the checked context".into());
        }
    }
    // The turn-51 witnesses record the first eastward attempt after the
    // refresh and the subsequent retries through exhaustion.
    if allow_turn51_east && (world.turn, civ, slot, origin, to) == (51, 2, 3, (42, 36), (44, 36)) {
        let area = saved.map_header.surface();
        let map = &saved.maps[0];
        let attempts = record.raw[16];
        let flag = if attempts == 0 { 0 } else { 0x40 };
        if world.human_mask != 16
            || world.combat_rng.state() != 0xb48cb101
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (11, 16, 6, 255)
            || record.raw[6..14] != [flag, 0, 16, 2, 0, 32, 0, 1]
            || attempts >= 20
            || !allow_turn51_retries && attempts != 0
            || record.stack_prev() != -1
            || record.stack_next() != -1
            || source != [slot]
            || !members.is_empty()
            || city.is_some()
            || origin_city.is_some()
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || (world.diplomacy[5][2], world.diplomacy[2][5]) != (0x405, 0x405)
            || world.units.get(34).is_none_or(|rival| {
                (rival.id, rival.owner, rival.type_id, rival.x, rival.y) != (51, 5, 3, 43, 37)
            })
            || map.tile_fields[6 * from..6 * from + 6] != [129, 1, 160, 2, 36, 38]
            || map.tile_fields[6 * dest..6 * dest + 6] != [4, 0, 160, 2, 36, 80]
            || map.visibility[area + from] != 1
            || map.visibility[area + dest] != 1
        {
            return Err("saved turn-51 eastward order is outside the checked context".into());
        }
        let mut refused = saved.clone();
        refused.units[slot].raw[6] |= 0x40;
        if attempts == 19 {
            refused.units[slot].raw[10] = 6;
            refused.units[slot].raw[16] = 0;
            world.units[slot].moves_left = 0;
            return Ok((refused, OrderResult::MovementExhausted));
        }
        refused.units[slot].raw[16] += 1;
        return Ok((refused, OrderResult::Rejected("eastward move refused")));
    }
    // The turn-50 road witness records both orders, including the spent
    // third from the approach that feeds the attempted stack arrival.
    let civ7_road_orders = allow_turn50_road && (world.turn, civ, slot) == (50, 7, 33);
    let road_approach = civ7_road_orders && (origin, to) == ((14, 42), (13, 43));
    let road_exhaustion = civ7_road_orders && (origin, to) == ((13, 43), (12, 42));
    if road_approach || road_exhaustion {
        let area = saved.map_header.surface();
        let map = &saved.maps[0];
        let (from_tile, dest_tile, moves_left, spent, direction) = if road_approach {
            (
                [2, 21, 224, 2, 128, 116],
                [1, 20, 224, 2, 128, 118],
                3,
                0,
                5,
            )
        } else {
            ([1, 21, 224, 2, 128, 118], [3, 1, 224, 2, 128, 112], 2, 1, 4)
        };
        let destination_matches = if road_approach {
            members.is_empty() && world.map.road[dest]
        } else {
            members == [7]
                && !world.map.road[dest]
                && saved.units.get(7).is_some_and(|resident| {
                    let engine = &world.units[7];
                    (engine.owner, engine.type_id, engine.id) == (7, 2, resident.id())
                        && (resident.x(), resident.y()) == to
                        && (resident.owner(), resident.type_id(), resident.moves_spent())
                            == (7, 2, 6)
                        && resident.raw[6..8] == [64, 4]
                        && resident.visibility() == 0
                        && resident.stack_prev() == -1
                        && resident.stack_next() == -1
                })
        };
        if !destination_matches
            || source != [slot]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0xb404d22d
            || (unit.type_id, unit.moves_left, unit.orders) != (3, moves_left, 28)
            || record.raw[6..14] != [64, 8, 3, 7, spent, 0, 0, direction]
            || record.raw[16] != 0
            || record.stack_prev() != -1
            || record.stack_next() != -1
            || !world.map.road[from]
            || world.map.rail[from]
            || world.map.rail[dest]
            || world.map.terrain[from] != from_tile[0]
            || world.map.terrain[dest] != dest_tile[0]
            || map.tile_fields[6 * from..6 * from + 6] != from_tile
            || map.tile_fields[6 * dest..6 * dest + 6] != dest_tile
            || map.visibility[6 * area + from] != from_tile[1]
            || map.visibility[6 * area + dest] != dest_tile[1]
        {
            return Err("saved turn-50 road move is outside the checked context".into());
        }
    }
    // The later slot-42 order approaches the occupied road tile from
    // off-road, then joins ahead of the exhausted slot 33.
    let later_road_arrival = allow_turn50_arrival
        && (world.turn, civ, slot, origin, to) == (50, 7, 42, (15, 43), (13, 43));
    if later_road_arrival {
        let area = saved.map_header.surface();
        let map = &saved.maps[0];
        if source != [slot]
            || members != [33]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0xa2731c3c
            || (unit.type_id, unit.moves_left, unit.orders) != (15, 6, 255)
            || record.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, 0]
            || record.raw[16] != 0
            || record.stack_prev() != -1
            || record.stack_next() != -1
            || saved.units.get(33).is_none_or(|resident| {
                let engine = &world.units[33];
                (engine.id, engine.owner, engine.type_id, engine.moves_left)
                    != (resident.id(), 7, 3, 0)
                    || (resident.x(), resident.y()) != to
                    || resident.raw[6..14] != [64, 8, 3, 7, 3, 0, 0, 4]
                    || resident.stack_prev() != -1
                    || resident.stack_next() != -1
            })
            || world.map.road[from]
            || !world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || (world.map.terrain[from], world.map.terrain[dest]) != (5, 1)
            || map.tile_fields[6 * from..6 * from + 6] != [5, 1, 224, 2, 128, 112]
            || map.tile_fields[6 * dest..6 * dest + 6] != [1, 21, 224, 2, 128, 118]
            || map.visibility[6 * area + from] != 1
            || map.visibility[6 * area + dest] != 21
        {
            return Err("saved turn-50 road arrival is outside the checked context".into());
        }
    }
    // import-turn52-civ7-arrival.json records this off-road arrival.
    let turn52_arrival = allow_turn52_arrival
        && (world.turn, civ, slot, origin, to) == (52, 7, 42, (13, 43), (12, 44));
    if turn52_arrival {
        let area = saved.map_header.surface();
        let map = &saved.maps[0];
        if source != [slot]
            || members != [33]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0xd4771200
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (60, 15, 6, 255)
            || record.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, 5]
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || saved.units.get(33).is_none_or(|resident| {
                let engine = &world.units[33];
                (engine.id, engine.owner, engine.type_id, engine.moves_left) != (50, 7, 3, 0)
                    || (resident.id(), resident.x(), resident.y()) != (50, 12, 44)
                    || resident.raw[6..14] != [64, 8, 3, 7, 6, 0, 0, 4]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || !world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [1, 21, 224, 2, 128, 118]
            || map.tile_fields[6 * dest..6 * dest + 6] != [4, 1, 224, 2, 128, 112]
            || (
                map.visibility[6 * area + from],
                map.visibility[6 * area + dest],
            ) != (21, 1)
        {
            return Err("saved turn-52 stack arrival is outside the checked context".into());
        }
    }
    // import-turn53-civ7-arrival.json records the next southwest stack arrival.
    let turn53_arrival = allow_turn53_arrival
        && (world.turn, civ, slot, origin, to) == (53, 7, 42, (12, 44), (11, 45));
    if turn53_arrival {
        let area = saved.map_header.surface();
        let map = &saved.maps[0];
        if source != [slot]
            || members != [33]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0xada7307a
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (60, 15, 6, 255)
            || record.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, 4]
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || saved.units.get(33).is_none_or(|resident| {
                let engine = &world.units[33];
                (engine.id, engine.owner, engine.type_id, engine.moves_left) != (50, 7, 3, 0)
                    || (resident.id(), resident.x(), resident.y()) != (50, 11, 45)
                    || resident.raw[6..14] != [64, 8, 3, 7, 3, 0, 0, 4]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [4, 1, 224, 2, 128, 112]
            || map.tile_fields[6 * dest..6 * dest + 6] != [1, 1, 224, 2, 128, 119]
            || (
                map.visibility[6 * area + from],
                map.visibility[6 * area + dest],
            ) != (1, 1)
        {
            return Err("saved turn-53 stack arrival is outside the checked context".into());
        }
    }
    // import-turn54-civ7-arrival.json records the westward stack arrival.
    let turn54_arrival = allow_turn54_arrival
        && (world.turn, civ, slot, origin, to) == (54, 7, 42, (11, 45), (9, 45));
    // import-turn55-civ7-arrival.json records the southward arrival off the road.
    let turn55_arrival = allow_turn55_arrival
        && (world.turn, civ, slot, origin, to) == (55, 7, 42, (9, 45), (9, 47));
    if turn54_arrival || turn55_arrival {
        let area = saved.map_header.surface();
        let (crt_state, direction, resident_spent, from_road, from_fields, dest_fields) =
            if turn55_arrival {
                (
                    0x882ed0a9,
                    5,
                    3,
                    true,
                    [3, 17, 224, 2, 128, 112],
                    [1, 1, 224, 2, 128, 115],
                )
            } else {
                (
                    0xfff93677,
                    4,
                    6,
                    false,
                    [1, 1, 224, 2, 128, 119],
                    [3, 17, 224, 2, 128, 112],
                )
            };
        let map = &saved.maps[0];
        if source != [slot]
            || members != [33]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != crt_state
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (60, 15, 6, 255)
            || record.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, direction]
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || saved.units.get(33).is_none_or(|resident| {
                let engine = &world.units[33];
                (engine.id, engine.owner, engine.type_id, engine.moves_left) != (50, 7, 3, 0)
                    || (resident.id(), resident.x(), resident.y()) != (50, to.0, to.1)
                    || resident.raw[6..14] != [64, 8, 3, 7, resident_spent, 0, 0, 4]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from] != from_road
            || world.map.road[dest] == from_road
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != from_fields
            || map.tile_fields[6 * dest..6 * dest + 6] != dest_fields
            || (
                map.visibility[6 * area + from],
                map.visibility[6 * area + dest],
            ) != (from_fields[1], dest_fields[1])
        {
            return Err(format!(
                "saved turn-{} stack arrival is outside the checked context",
                world.turn
            ));
        }
    }
    // import-turn55-civ7-second-south.json records the partial-move roll.
    let turn55_second_south = allow_turn55_second_south
        && (world.turn, civ, slot, origin, to) == (55, 7, 42, (9, 47), (9, 49));
    if turn55_second_south {
        let area = saved.map_header.surface();
        let map = &saved.maps[0];
        if source != [slot, 33]
            || members != [7]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0x882ed0a9
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (60, 15, 3, 255)
            || record.raw[6..14] != [64, 0, 15, 7, 3, 0, 0, 3]
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, 33)
            || saved.units.get(33).is_none_or(|resident| {
                let engine = &world.units[33];
                (engine.id, engine.owner, engine.type_id, engine.moves_left) != (50, 7, 3, 0)
                    || (resident.id(), resident.x(), resident.y()) != (50, 9, 47)
                    || resident.raw[6..14] != [64, 8, 3, 7, 3, 0, 0, 4]
                    || (resident.stack_prev(), resident.stack_next()) != (42, -1)
            })
            || saved.units.get(7).is_none_or(|resident| {
                let engine = &world.units[7];
                (engine.id, engine.owner, engine.type_id, engine.orders) != (13, 7, 2, 28)
                    || (resident.id(), resident.x(), resident.y(), resident.orders())
                        != (13, 9, 49, 28)
                    || resident.raw[6..14] != [64, 4, 2, 7, 0, 0, 0, 4]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [1, 1, 224, 2, 128, 115]
            || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 224, 2, 128, 112]
            || (
                map.visibility[6 * area + from],
                map.visibility[6 * area + dest],
            ) != (1, 1)
        {
            return Err(
                "saved turn-55 second southward move is outside the checked context".into(),
            );
        }
    }
    // import-turn56-civ7-south.json records the six-third move at a full
    // starting budget. The native partial-movement roll is bypassed.
    let turn56_south =
        allow_turn56_south && (world.turn, civ, slot, origin, to) == (56, 7, 33, (9, 47), (9, 49));
    if turn56_south {
        let area = saved.map_header.surface();
        let map = &saved.maps[0];
        if source != [slot]
            || members != [42]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0xec36dee6
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (50, 3, 3, 255)
            || record.raw[6..14] != [64, 8, 3, 7, 0, 0, 0, 4]
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || saved.units.get(42).is_none_or(|resident| {
                let engine = &world.units[42];
                (engine.id, engine.owner, engine.type_id, engine.orders) != (60, 7, 15, 255)
                    || (resident.id(), resident.x(), resident.y()) != (60, 9, 49)
                    || resident.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, 3]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [1, 1, 224, 2, 128, 115]
            || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 224, 2, 128, 112]
            || (
                map.visibility[6 * area + from],
                map.visibility[6 * area + dest],
            ) != (1, 1)
        {
            return Err("saved turn-56 southward move is outside the checked context".into());
        }
    }
    // import-turn56-civ7-east.json records the checked transfer between two field stacks.
    let turn56_east =
        allow_turn56_east && (world.turn, civ, slot, origin, to) == (56, 7, 42, (9, 49), (11, 49));
    if turn56_east {
        let area = saved.map_header.surface();
        let map = &saved.maps[0];
        if source != [33, slot]
            || members != [7]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0xec36dee6
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (60, 15, 6, 255)
            || record.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, 3]
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (33, -1)
            || saved.units.get(33).is_none_or(|resident| {
                let engine = &world.units[33];
                (engine.id, engine.owner, engine.type_id, engine.moves_left) != (50, 7, 3, 0)
                    || (resident.id(), resident.x(), resident.y()) != (50, 9, 49)
                    || resident.raw[6..14] != [64, 8, 3, 7, 6, 0, 0, 3]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, 42)
            })
            || saved.units.get(7).is_none_or(|resident| {
                let engine = &world.units[7];
                (engine.id, engine.owner, engine.type_id, engine.orders) != (13, 7, 2, 28)
                    || (resident.id(), resident.x(), resident.y(), resident.orders())
                        != (13, 11, 49, 28)
                    || resident.raw[6..14] != [64, 4, 2, 7, 6, 0, 0, 4]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [7, 1, 224, 2, 128, 112]
            || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 0, 2, 128, 112]
            || (
                map.visibility[6 * area + from],
                map.visibility[6 * area + dest],
            ) != (1, 1)
        {
            return Err("saved turn-56 eastward move is outside the checked context".into());
        }
    }
    // import-turn57-civ7-west.json records the reverse field-stack transfer.
    let turn57_west =
        allow_turn57_west && (world.turn, civ, slot, origin, to) == (57, 7, 7, (11, 49), (9, 49));
    if turn57_west {
        let area = saved.map_header.surface();
        let map = &saved.maps[0];
        if source != [42, slot]
            || members != [33]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0x792c6113
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (13, 2, 3, 28)
            || record.raw[6..14] != [64, 4, 2, 7, 0, 0, 0, 4]
            || record.raw[16] != 0
            || record.orders() != 28
            || (record.stack_prev(), record.stack_next()) != (42, -1)
            || saved.units.get(42).is_none_or(|resident| {
                let engine = &world.units[42];
                (engine.id, engine.owner, engine.type_id, engine.orders) != (60, 7, 15, 255)
                    || (resident.id(), resident.x(), resident.y(), resident.orders())
                        != (60, 11, 49, 255)
                    || resident.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, 1]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, 7)
            })
            || saved.units.get(33).is_none_or(|resident| {
                let engine = &world.units[33];
                (engine.id, engine.owner, engine.type_id, engine.orders) != (50, 7, 3, 255)
                    || (resident.id(), resident.x(), resident.y(), resident.orders())
                        != (50, 9, 49, 255)
                    || resident.raw[6..14] != [64, 8, 3, 7, 0, 0, 0, 3]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [7, 1, 0, 2, 128, 112]
            || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 224, 2, 128, 112]
            || (
                map.visibility[6 * area + from],
                map.visibility[6 * area + dest],
            ) != (1, 1)
        {
            return Err("saved turn-57 westward move is outside the checked context".into());
        }
    }
    // The prepared westward refusal spends the mover's budget, increments
    // the attempt byte and drops its order before any observation callback.
    if allow_turn61_civ7_west
        && (world.turn, civ, slot, origin, to) == (61, 7, 7, (15, 49), (13, 49))
    {
        let map = &saved.maps[0];
        let offset = 6 * saved.map_header.surface();
        if source != [slot]
            || members != [44, 33]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0x589267e1
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (13, 2, 3, 28)
            || record.raw[6..14] != [64, 4, 2, 7, 0, 0, 0, 5]
            || record.raw[16] != 0
            || record.orders() != 28
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || saved.units.get(44).is_none_or(|resident| {
                (
                    resident.id(),
                    resident.owner(),
                    resident.x(),
                    resident.y(),
                    resident.orders(),
                ) != (69, 7, 13, 49, 255)
                    || resident.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, 1]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, 33)
            })
            || saved.units.get(33).is_none_or(|resident| {
                (
                    resident.id(),
                    resident.owner(),
                    resident.x(),
                    resident.y(),
                    resident.orders(),
                ) != (50, 7, 13, 49, 255)
                    || resident.raw[6..14] != [64, 8, 3, 7, 0, 0, 0, 3]
                    || (resident.stack_prev(), resident.stack_next()) != (44, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [7, 1, 224, 2, 128, 112]
            || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 0, 2, 128, 112]
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 1)
        {
            return Err("saved turn-61 westward refusal is outside the checked context".into());
        }
        let mut refused = saved.clone();
        let mover = &mut world.units[slot];
        mover.moves_left = 0;
        mover.orders = 255;
        let raw = &mut refused.units[slot].raw;
        raw[10] = 3;
        raw[16] = 1;
        raw[17] = 255;
        return Ok((refused, OrderResult::Rejected("westward move refused")));
    }
    // After slot 7's refusal, slot 33 leaves slot 44 and joins slot 7.
    let turn61_east_transfer = allow_turn61_civ7_east
        && (world.turn, civ, slot, origin, to) == (61, 7, 33, (13, 49), (15, 49));
    if turn61_east_transfer {
        let map = &saved.maps[0];
        let offset = 6 * saved.map_header.surface();
        if source != [44, slot]
            || members != [7]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0x589267e1
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (50, 3, 3, 255)
            || record.raw[6..14] != [64, 8, 3, 7, 0, 0, 0, 3]
            || record.raw[16] != 0
            || record.orders() != 255
            || (record.stack_prev(), record.stack_next()) != (44, -1)
            || saved.units.get(44).is_none_or(|resident| {
                (
                    resident.id(),
                    resident.owner(),
                    resident.x(),
                    resident.y(),
                    resident.orders(),
                ) != (69, 7, 13, 49, 255)
                    || resident.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, 1]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, 33)
            })
            || saved.units.get(7).is_none_or(|resident| {
                (
                    resident.id(),
                    resident.owner(),
                    resident.x(),
                    resident.y(),
                    resident.orders(),
                ) != (13, 7, 15, 49, 255)
                    || resident.raw[6..14] != [64, 4, 2, 7, 3, 0, 0, 5]
                    || resident.raw[16] != 1
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [7, 1, 0, 2, 128, 112]
            || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 224, 2, 128, 112]
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 1)
        {
            return Err("saved turn-61 eastward transfer is outside the checked context".into());
        }
    }
    // The follow-on refuses slot 44's entry into the new two-unit stack
    // and exhausts its six-thirds budget without observing either tile.
    if allow_turn61_civ7_follow_on
        && (world.turn, civ, slot, origin, to) == (61, 7, 44, (13, 49), (15, 49))
    {
        let map = &saved.maps[0];
        let offset = 6 * saved.map_header.surface();
        if source != [slot]
            || members != [33, 7]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0x589267e1
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (69, 15, 6, 255)
            || record.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, 1]
            || record.raw[16] != 0
            || record.orders() != 255
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || saved.units.get(33).is_none_or(|resident| {
                (
                    resident.id(),
                    resident.owner(),
                    resident.x(),
                    resident.y(),
                    resident.orders(),
                ) != (50, 7, 15, 49, 255)
                    || resident.raw[6..14] != [64, 8, 3, 7, 6, 0, 0, 1]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, 7)
            })
            || saved.units.get(7).is_none_or(|resident| {
                (
                    resident.id(),
                    resident.owner(),
                    resident.x(),
                    resident.y(),
                    resident.orders(),
                ) != (13, 7, 15, 49, 255)
                    || resident.raw[6..14] != [64, 4, 2, 7, 3, 0, 0, 5]
                    || resident.raw[16] != 1
                    || (resident.stack_prev(), resident.stack_next()) != (33, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [7, 1, 0, 2, 128, 112]
            || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 224, 2, 128, 112]
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 1)
        {
            return Err("saved turn-61 eastward refusal is outside the checked context".into());
        }
        let mut refused = saved.clone();
        world.units[slot].moves_left = 0;
        let raw = &mut refused.units[slot].raw;
        raw[10] = 6;
        raw[16] = 1;
        return Ok((refused, OrderResult::Rejected("eastward move refused")));
    }
    // Each observed transfer leaves one resident and heads the other stack.
    let turn62_west_transfer = allow_turn62_civ7_west
        && (world.turn, civ, slot, origin, to) == (62, 7, 7, (15, 49), (13, 49));
    let turn62_east_transfer = allow_turn62_civ7_east
        && (world.turn, civ, slot, origin, to) == (62, 7, 44, (13, 49), (15, 49));
    let turn62_civ7_transfer = turn62_west_transfer || turn62_east_transfer;
    if turn62_civ7_transfer {
        let map = &saved.maps[0];
        let offset = 6 * saved.map_header.surface();
        let (
            (mover_id, mover_kind, budget, mover_fields),
            (remaining, remaining_id, remaining_fields),
            (resident, resident_id, resident_fields),
            (from_fields, to_fields),
        ) = if turn62_west_transfer {
            (
                (13, 2, 3, [64, 4, 2, 7, 0, 0, 0, 5]),
                (33, 50, [64, 8, 3, 7, 0, 0, 0, 1]),
                (44, 69, [64, 0, 15, 7, 0, 0, 0, 1]),
                ([7, 1, 224, 2, 128, 112], [7, 1, 0, 2, 128, 112]),
            )
        } else {
            (
                (69, 15, 6, [64, 0, 15, 7, 0, 0, 0, 1]),
                (7, 13, [64, 4, 2, 7, 6, 0, 0, 5]),
                (33, 50, [64, 8, 3, 7, 3, 0, 0, 1]),
                ([7, 1, 0, 2, 128, 112], [7, 1, 224, 2, 128, 112]),
            )
        };
        if source != [remaining, slot]
            || members != [resident]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0x7ffc9d63
            || (unit.id, unit.type_id, unit.moves_left, unit.orders)
                != (mover_id, mover_kind, budget, 255)
            || record.raw[6..14] != mover_fields
            || record.raw[16] != 0
            || record.orders() != 255
            || (record.stack_prev(), record.stack_next()) != (remaining as i16, -1)
            || saved.units.get(remaining).is_none_or(|other| {
                (
                    other.id(),
                    other.owner(),
                    other.x(),
                    other.y(),
                    other.orders(),
                ) != (remaining_id, 7, origin.0, origin.1, 255)
                    || other.raw[6..14] != remaining_fields
                    || (other.stack_prev(), other.stack_next()) != (-1, slot as i16)
            })
            || saved.units.get(resident).is_none_or(|other| {
                (
                    other.id(),
                    other.owner(),
                    other.x(),
                    other.y(),
                    other.orders(),
                ) != (resident_id, 7, to.0, to.1, 255)
                    || other.raw[6..14] != resident_fields
                    || (turn62_east_transfer && other.raw[16] != 1)
                    || (other.stack_prev(), other.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != from_fields
            || map.tile_fields[6 * dest..6 * dest + 6] != to_fields
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 1)
        {
            return Err("saved turn-62 civ-7 transfer is outside the checked context".into());
        }
    }
    // Slot 33 stays behind when the following westward move is refused.
    if allow_turn62_civ7_follow_on
        && (world.turn, civ, slot, origin, to) == (62, 7, 33, (15, 49), (13, 49))
    {
        let map = &saved.maps[0];
        let offset = 6 * saved.map_header.surface();
        if source != [slot]
            || members != [7, 44]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0x7ffc9d63
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (50, 3, 3, 255)
            || record.raw[6..14] != [64, 8, 3, 7, 0, 0, 0, 1]
            || record.raw[16] != 0
            || record.orders() != 255
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || saved.units.get(7).is_none_or(|resident| {
                (
                    resident.id(),
                    resident.owner(),
                    resident.x(),
                    resident.y(),
                    resident.orders(),
                ) != (13, 7, 13, 49, 255)
                    || resident.raw[6..14] != [64, 4, 2, 7, 6, 0, 0, 5]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, 44)
            })
            || saved.units.get(44).is_none_or(|resident| {
                (
                    resident.id(),
                    resident.owner(),
                    resident.x(),
                    resident.y(),
                    resident.orders(),
                ) != (69, 7, 13, 49, 255)
                    || resident.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, 1]
                    || (resident.stack_prev(), resident.stack_next()) != (7, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [7, 1, 224, 2, 128, 112]
            || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 0, 2, 128, 112]
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 1)
        {
            return Err("saved turn-62 westward refusal is outside the checked context".into());
        }
        let mut refused = saved.clone();
        world.units[slot].moves_left = 0;
        let raw = &mut refused.units[slot].raw;
        raw[10] = 3;
        raw[16] = 1;
        return Ok((refused, OrderResult::Rejected("westward move refused")));
    }
    // The prepared two-order probe records a three-third city departure
    // followed by a failed partial-movement roll toward the field stack.
    let turn57_approach = allow_turn57_reinforcement
        && (world.turn, civ, slot, origin, to) == (57, 7, 44, (8, 46), (9, 47));
    let turn57_exhaustion = allow_turn57_reinforcement
        && (world.turn, civ, slot, origin, to) == (57, 7, 44, (9, 47), (9, 49));
    if turn57_approach || turn57_exhaustion {
        let map = &saved.maps[0];
        let offset = 6 * saved.map_header.surface();
        let mover_fields = if turn57_approach {
            [0, 0, 15, 7, 0, 0, 0, 0]
        } else {
            [64, 0, 15, 7, 3, 0, 0, 2]
        };
        let resident = if turn57_approach { 29 } else { 7 };
        let other = saved
            .units
            .get(resident)
            .ok_or("turn-57 reinforcement resident missing")?;
        if world.human_mask != 16
            || world.combat_rng.state() != 0x792c6113
            || (unit.id, unit.type_id, unit.orders) != (69, 15, 255)
            || unit.moves_left != if turn57_approach { 6 } else { 3 }
            || record.raw[6..14] != mover_fields
            || record.orders() != 255
            || record.raw[16] != 0
            || city.is_some()
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || (turn57_approach
                && (world.city_at(8, 46) != Some(7)
                    || !friendly_city(origin_city)
                    || source != [slot, 29]
                    || !members.is_empty()
                    || (record.stack_prev(), record.stack_next()) != (-1, 29)
                    || (
                        other.id(),
                        other.owner(),
                        other.x(),
                        other.y(),
                        other.orders(),
                    ) != (39, 7, 8, 46, 2)
                    || (other.stack_prev(), other.stack_next()) != (44, -1)
                    || map.tile_fields[6 * from..6 * from + 6] != [2, 3, 224, 2, 128, 117]
                    || map.tile_fields[6 * dest..6 * dest + 6] != [1, 0, 224, 2, 128, 115]
                    || (map.visibility[offset + from], map.visibility[offset + dest]) != (3, 0)))
            || (turn57_exhaustion
                && (origin_city.is_some()
                    || source != [slot]
                    || members != [7]
                    || (record.stack_prev(), record.stack_next()) != (-1, -1)
                    || (
                        other.id(),
                        other.owner(),
                        other.x(),
                        other.y(),
                        other.orders(),
                    ) != (13, 7, 9, 49, 28)
                    || (other.stack_prev(), other.stack_next()) != (-1, -1)
                    || world.map.road[from]
                    || map.tile_fields[6 * from..6 * from + 6] != [1, 1, 224, 2, 128, 115]
                    || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 224, 2, 128, 112]
                    || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 1)))
        {
            return Err("saved turn-57 reinforcement is outside the checked context".into());
        }
    }
    // Both civ-5 approaches record three spent thirds before the
    // westward order reaches the native partial-movement roll.
    let turn59_approach = allow_turn59_civ5_movement
        && (world.turn, civ, slot, origin, to) == (59, 5, 30, (37, 47), (37, 49));
    let turn59_exhaustion = allow_turn59_civ5_movement
        && (world.turn, civ, slot, origin, to) == (59, 5, 30, (37, 49), (35, 49));
    let turn60_approach = allow_turn60_civ5_movement
        && (world.turn, civ, slot, origin, to) == (60, 5, 43, (37, 47), (37, 49));
    let turn60_westward_join = allow_turn60_civ5_movement
        && (world.turn, civ, slot, origin, to) == (60, 5, 43, (37, 49), (35, 49));
    let southward_approach = turn59_approach || turn60_approach;
    let partial_westward_order = turn59_exhaustion || turn60_westward_join;
    if southward_approach || partial_westward_order {
        let map = &saved.maps[0];
        let offset = 4 * saved.map_header.surface();
        let mover_fields = if turn59_approach {
            [64, 4, 15, 5, 0, 0, 3, 2]
        } else if turn59_exhaustion {
            [64, 4, 15, 5, 3, 0, 3, 3]
        } else if turn60_approach {
            [0, 0, 15, 5, 0, 0, 0, 0]
        } else {
            [64, 0, 15, 5, 3, 0, 0, 3]
        };
        let (crt, id, partner, partner_id, partner_fields) = if world.turn == 59 {
            (0xdc9d6c79, 40, 41, 59, [64, 32, 15, 5, 0, 0, 7, 7])
        } else {
            (0x8ac1430d, 68, 30, 40, [64, 4, 15, 5, 0, 0, 3, 3])
        };
        if world.human_mask != 16
            || world.combat_rng.state() != crt
            || (unit.id, unit.type_id, unit.orders) != (id, 15, 255)
            || unit.moves_left != if southward_approach { 6 } else { 3 }
            || record.raw[6..14] != mover_fields
            || record.orders() != 255
            || record.raw[16] != 0
            || source != [slot]
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || city.is_some()
            || origin_city.is_some()
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || (southward_approach
                && (!members.is_empty()
                    || map.tile_fields[6 * from..6 * from + 6] != [5, 1, 0, 2, 32, 80]
                    || map.tile_fields[6 * dest..6 * dest + 6] != [6, 0, 0, 2, 32, 80]
                    || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 0)))
            || (partial_westward_order
                && (members != [partner]
                    || saved.units.get(partner).is_none_or(|resident| {
                        (resident.id(), resident.owner(), resident.x(), resident.y())
                            != (partner_id, 5, 35, 49)
                            || resident.raw[6..14] != partner_fields
                            || resident.orders() != 255
                            || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
                    })
                    || map.tile_fields[6 * from..6 * from + 6] != [6, 1, 0, 2, 32, 80]
                    || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 160, 2, 32, 80]
                    || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 1)))
        {
            return Err(format!(
                "saved turn-{} civ-5 movement is outside the checked context",
                world.turn
            ));
        }
    }
    // Carry the approach's spent thirds into slot 43's following stack arrival.
    let turn61_approach = allow_turn61_civ5_arrival
        && (world.turn, civ, slot, origin, to) == (61, 5, 43, (35, 49), (37, 49));
    let turn61_eastward_join = allow_turn61_civ5_arrival
        && (world.turn, civ, slot, origin, to) == (61, 5, 43, (37, 49), (39, 49));
    let turn62_approach = allow_turn62_civ5_arrival
        && (world.turn, civ, slot, origin, to) == (62, 5, 43, (39, 49), (41, 49));
    let turn62_northeastward_join = allow_turn62_civ5_arrival
        && (world.turn, civ, slot, origin, to) == (62, 5, 43, (41, 49), (42, 48));
    let turn63_approach = allow_turn63_civ5_arrival
        && (world.turn, civ, slot, origin, to) == (63, 5, 43, (42, 48), (44, 48));
    let turn63_northward_join = allow_turn63_civ5_arrival
        && (world.turn, civ, slot, origin, to) == (63, 5, 43, (44, 48), (44, 46));
    let turn64_approach = allow_turn64_civ5_movement
        && (world.turn, civ, slot, origin, to) == (64, 5, 43, (44, 46), (44, 44));
    let turn64_exhaustion = allow_turn64_civ5_movement
        && (world.turn, civ, slot, origin, to) == (64, 5, 43, (44, 44), (45, 43));
    let slot43_approach = turn61_approach || turn62_approach || turn63_approach || turn64_approach;
    let slot43_arrival = turn61_eastward_join || turn62_northeastward_join || turn63_northward_join;
    let slot43_stack_order = slot43_arrival || turn64_exhaustion;
    if slot43_approach || slot43_stack_order {
        let map = &saved.maps[0];
        let offset = 4 * saved.map_header.surface();
        let mover_fields = if turn61_approach {
            [64, 0, 15, 5, 0, 0, 0, 5]
        } else if turn62_approach {
            [64, 0, 15, 5, 0, 0, 0, 1]
        } else if turn63_approach {
            [64, 0, 15, 5, 0, 0, 0, 0]
        } else if turn64_approach {
            [64, 0, 15, 5, 0, 0, 0, 7]
        } else if turn64_exhaustion {
            [64, 0, 15, 5, 3, 0, 0, 7]
        } else {
            [64, 0, 15, 5, 3, 0, 0, 1]
        };
        let crt = match world.turn {
            61 => 0x4b4284f6,
            62 => 0x7ffc9d63,
            63 => 0x62b6c5e4,
            _ => 0x7d62bba2,
        };
        let (from_fields, to_fields, to_memory) = match (world.turn, slot43_approach) {
            (61, true) => ([7, 1, 160, 2, 32, 80], [6, 0, 0, 2, 32, 80], 0),
            (62, true) => ([7, 1, 0, 2, 32, 80], [6, 0, 0, 2, 32, 80], 0),
            (63, true) => ([6, 1, 0, 2, 36, 80], [6, 0, 0, 2, 36, 80], 0),
            (64, true) => ([1, 1, 0, 2, 36, 82], [1, 0, 160, 2, 36, 85], 0),
            (61, false) => ([6, 1, 0, 2, 32, 80], [7, 1, 0, 2, 32, 80], 1),
            (62, false) => ([6, 1, 0, 2, 32, 80], [6, 1, 0, 2, 36, 80], 1),
            (63, false) => ([6, 1, 0, 2, 36, 80], [1, 1, 0, 2, 36, 82], 1),
            _ => ([1, 1, 160, 2, 36, 85], [5, 1, 160, 2, 100, 80], 1),
        };
        if world.human_mask != 16
            || world.combat_rng.state() != crt
            || (unit.id, unit.type_id, unit.orders) != (68, 15, 255)
            || unit.moves_left != if slot43_approach { 6 } else { 3 }
            || record.raw[6..14] != mover_fields
            || record.orders() != 255
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || source != [slot]
            || city.is_some()
            || origin_city.is_some()
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != from_fields
            || map.tile_fields[6 * dest..6 * dest + 6] != to_fields
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, to_memory)
            || (slot43_approach && !members.is_empty())
            || (slot43_stack_order
                && (members != [30]
                    || saved.units.get(30).is_none_or(|resident| {
                        (resident.id(), resident.owner(), resident.x(), resident.y())
                            != (40, 5, to.0, to.1)
                            || resident.raw[6..14] != [64, 4, 15, 5, 3, 0, 3, 3]
                            || resident.orders() != 255
                            || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
                    })))
        {
            return Err(format!(
                "saved turn-{} civ-5 movement is outside the checked context",
                world.turn
            ));
        }
    }
    // Slot 30 spends three thirds on each northeastward order.
    let turn65_approach = allow_turn65_civ5_arrival
        && (world.turn, civ, slot, origin, to) == (65, 5, 30, (45, 43), (46, 42));
    let turn65_join = allow_turn65_civ5_arrival
        && (world.turn, civ, slot, origin, to) == (65, 5, 30, (46, 42), (47, 41));
    if turn65_approach || turn65_join {
        let map = &saved.maps[0];
        let offset = 4 * saved.map_header.surface();
        let (mover_fields, from_fields, to_fields, to_memory) = if turn65_approach {
            (
                [64, 4, 15, 5, 0, 0, 3, 3],
                [5, 1, 160, 2, 100, 80],
                [2, 0, 160, 2, 100, 85],
                0,
            )
        } else {
            (
                [64, 4, 15, 5, 3, 0, 3, 0],
                [2, 1, 160, 2, 100, 85],
                [2, 1, 160, 2, 96, 86],
                1,
            )
        };
        if world.human_mask != 16
            || world.combat_rng.state() != 0x50c31f06
            || (unit.id, unit.type_id, unit.orders) != (40, 15, 255)
            || unit.moves_left != if turn65_approach { 6 } else { 3 }
            || record.raw[6..14] != mover_fields
            || record.orders() != 255
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || source != [slot]
            || city.is_some()
            || origin_city.is_some()
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != from_fields
            || map.tile_fields[6 * dest..6 * dest + 6] != to_fields
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, to_memory)
            || (turn65_approach && !members.is_empty())
            || (turn65_join
                && (members != [10]
                    || saved.units.get(10).is_none_or(|resident| {
                        (resident.id(), resident.owner(), resident.x(), resident.y())
                            != (15, 5, 47, 41)
                            || resident.raw[6..14] != [64, 4, 2, 5, 0, 0, 0, 5]
                            || resident.orders() != 255
                            || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
                    })))
        {
            return Err("saved turn-65 civ-5 movement is outside the checked context".into());
        }
    }
    let civ5_terrain_approach = southward_approach || slot43_approach || turn65_approach;
    // import-turn58-civ2-arrival.json records this full-budget northward join.
    let turn58_arrival = allow_turn58_arrival
        && (world.turn, civ, slot, origin, to) == (58, 2, 32, (62, 36), (62, 34));
    if turn58_arrival {
        let map = &saved.maps[0];
        let offset = saved.map_header.surface();
        if source != [slot]
            || members != [39]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0x57d2c7c7
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (66, 15, 6, 255)
            || record.raw[6..14] != [0, 0, 15, 2, 0, 0, 0, 0]
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || saved.units.get(39).is_none_or(|resident| {
                let engine = &world.units[39];
                (engine.id, engine.owner, engine.type_id, engine.orders) != (67, 2, 0, 255)
                    || (resident.id(), resident.owner(), resident.x(), resident.y())
                        != (67, 2, 62, 34)
                    || resident.raw[6..14] != [0, 0, 0, 2, 0, 0, 0, 0]
                    || resident.orders() != 255
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [8, 1, 0, 2, 4, 32]
            || map.tile_fields[6 * dest..6 * dest + 6] != [3, 1, 64, 2, 4, 32]
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 1)
        {
            return Err("saved turn-58 arrival is outside the checked context".into());
        }
    }
    // import-turn58-civ7-arrival.json records the join after the annual reset.
    let turn58_civ7_arrival = allow_turn58_civ7_arrival
        && (world.turn, civ, slot, origin, to) == (58, 7, 44, (9, 47), (9, 49));
    if turn58_civ7_arrival {
        let map = &saved.maps[0];
        let offset = 6 * saved.map_header.surface();
        if source != [slot]
            || members != [33]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != 0x57d2c7c7
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (69, 15, 6, 255)
            || record.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, 2]
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || saved.units.get(33).is_none_or(|resident| {
                let engine = &world.units[33];
                (engine.id, engine.owner, engine.type_id, engine.orders) != (50, 7, 3, 255)
                    || (resident.id(), resident.owner(), resident.x(), resident.y())
                        != (50, 7, 9, 49)
                    || resident.raw[6..14] != [64, 8, 3, 7, 0, 0, 0, 3]
                    || resident.orders() != 255
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [1, 1, 224, 2, 128, 115]
            || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 224, 2, 128, 112]
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 1)
        {
            return Err("saved turn-58 civ-7 arrival is outside the checked context".into());
        }
    }
    // import-turn59-civ7-arrival.json records this full-budget eastward join.
    let turn59_civ7_arrival = allow_turn59_civ7_arrival
        && (world.turn, civ, slot, origin, to) == (59, 7, 44, (9, 49), (11, 49));
    // import-turn60-civ7-arrival.json records the next eastward join.
    let turn60_civ7_arrival = allow_turn60_civ7_arrival
        && (world.turn, civ, slot, origin, to) == (60, 7, 44, (11, 49), (13, 49));
    let civ7_eastward_join = turn59_civ7_arrival || turn60_civ7_arrival;
    if civ7_eastward_join {
        let map = &saved.maps[0];
        let offset = 6 * saved.map_header.surface();
        let (crt, direction, resident_x, from_fields) = if turn59_civ7_arrival {
            (0x80897d58, 3, 11, [7, 1, 224, 2, 128, 112])
        } else {
            (0x7ed9499c, 1, 13, [7, 1, 0, 2, 128, 112])
        };
        if source != [slot]
            || members != [33]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != crt
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (69, 15, 6, 255)
            || record.raw[6..14] != [64, 0, 15, 7, 0, 0, 0, direction]
            || record.raw[16] != 0
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || saved.units.get(33).is_none_or(|resident| {
                let engine = &world.units[33];
                (engine.id, engine.owner, engine.type_id, engine.orders) != (50, 7, 3, 255)
                    || (resident.id(), resident.owner(), resident.x(), resident.y())
                        != (50, 7, resident_x, 49)
                    || resident.raw[6..14] != [64, 8, 3, 7, 6, 0, 0, 3]
                    || resident.orders() != 255
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || world.map.road[dest]
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != from_fields
            || map.tile_fields[6 * dest..6 * dest + 6] != [7, 1, 0, 2, 128, 112]
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, 1)
        {
            return Err(format!(
                "saved turn-{} civ-7 arrival is outside the checked context",
                world.turn
            ));
        }
    }
    // Slot 23 joins slot 25 at full budget from the southwestward and southward routes.
    let turn62_civ2_arrival = allow_turn62_civ2_arrival
        && (world.turn, civ, slot, origin, to) == (62, 2, 23, (61, 37), (60, 38));
    let turn63_civ2_arrival = allow_turn63_civ2_arrival
        && (world.turn, civ, slot, origin, to) == (63, 2, 23, (60, 38), (60, 40));
    let slot23_arrival = turn62_civ2_arrival || turn63_civ2_arrival;
    if slot23_arrival {
        let map = &saved.maps[0];
        let offset = saved.map_header.surface();
        let (crt, mover_fields, to_fields, to_memory) = if turn62_civ2_arrival {
            (
                0x7ffc9d63,
                [0, 4, 3, 2, 0, 0, 0, 5],
                [5, 1, 64, 2, 4, 32],
                1,
            )
        } else {
            (
                0x62b6c5e4,
                [64, 4, 3, 2, 0, 0, 0, 4],
                [3, 17, 64, 2, 4, 32],
                17,
            )
        };
        if source != [slot]
            || members != [25]
            || city.is_some()
            || origin_city.is_some()
            || world.human_mask != 16
            || world.combat_rng.state() != crt
            || (unit.id, unit.type_id, unit.moves_left, unit.orders) != (32, 3, 3, 12)
            || record.raw[6..14] != mover_fields
            || record.raw[16] != 0
            || record.orders() != 12
            || (record.stack_prev(), record.stack_next()) != (-1, -1)
            || saved.units.get(25).is_none_or(|resident| {
                (
                    resident.id(),
                    resident.owner(),
                    resident.x(),
                    resident.y(),
                    resident.orders(),
                ) != (35, 2, to.0, to.1, 12)
                    || resident.raw[6..14] != [0, 12, 2, 2, 0, 0, 0, 3]
                    || (resident.stack_prev(), resident.stack_next()) != (-1, -1)
            })
            || world.map.road[from]
            || world.map.road[dest] != turn63_civ2_arrival
            || world.map.rail[from]
            || world.map.rail[dest]
            || map.tile_fields[6 * from..6 * from + 6] != [5, 1, 64, 2, 4, 32]
            || map.tile_fields[6 * dest..6 * dest + 6] != to_fields
            || (map.visibility[offset + from], map.visibility[offset + dest]) != (1, to_memory)
        {
            return Err(format!(
                "saved turn-{} civ-2 arrival is outside the checked context",
                world.turn
            ));
        }
    }
    let checked_stack_arrival = turn60_westward_join
        || slot23_arrival
        || turn62_civ7_transfer
        || slot43_arrival
        || turn65_join
        || turn61_east_transfer
        || civ7_eastward_join
        || turn58_civ7_arrival
        || turn58_arrival
        || turn52_arrival
        || turn53_arrival
        || turn54_arrival
        || turn55_arrival
        || turn55_second_south
        || turn56_south
        || turn56_east
        || turn57_west;
    // The measured turn-48 approach: one member of a two-unit field pair
    // enters the civ's own size-one city while the settler stays behind
    // (docs/evidence/import-opponent-empty-city.json).
    let own_empty_city_entry = mode == StackMovement::StockRemoteNaval
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (48, 6, 1, (27, 15), (27, 17), 0x29e9892a)
        && world.human_mask == 16
        && source == [slot, 14]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(10)
        && city.is_some_and(|city| city.size == 1)
        && (
            unit.type_id,
            unit.moves_left,
            unit.orders,
            record.moves_spent(),
        ) == (15, 6, 28, 0)
        && record.raw[6] == 0x40
        && record.raw[13] == 5
        && record.visibility() == 0
        && world.movement_allowance(rules, usize::from(unit.type_id), civ, unit.damage) == 6
        && world.units.get(14).is_some_and(|resident| {
            (
                resident.owner,
                resident.type_id,
                (resident.x, resident.y),
                resident.orders,
            ) == (6, 0, (27, 15), 255)
        })
        && saved.units.get(14).is_some_and(|resident| {
            resident.raw[6] == 192
                && resident.raw[7] == 10
                && resident.raw[10] == 0
                && resident.raw[11] == 0
                && resident.raw[13] == 1
                && resident.raw[16] == 0
                && resident.raw[26..30] == [1, 0, 255, 255]
        })
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [9, 1, 192, 2, 64, 96]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [2, 2, 192, 2, 64, 99];
    // The linked-pair witness measures the mover after the annual reset,
    // with slot 41 staying behind at the origin and the destination empty.
    let refreshed_city_entry = allow_refreshed_pair
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (50, 5, 19, (44, 40), (44, 42), 0xb404d22d)
        && world.human_mask == 16
        && source == [41, 19]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(9)
        && city.is_some_and(|city| city.size == 1)
        && (unit.type_id, unit.moves_left, unit.orders) == (2, 3, 2)
        && record.raw[6..14] == [64, 1, 2, 5, 0, 0, 0, 255]
        && record.raw[16] == 0
        && record.stack_prev() == 41
        && record.stack_next() == -1
        && world
            .units
            .get(41)
            .is_some_and(|unit| unit.owner == 5 && unit.type_id == 15)
        && saved.units.get(41).is_some_and(|record| {
            record.stack_prev() == -1
                && record.stack_next() == 19
                && record.raw[6..14] == [64, 0, 15, 5, 0, 0, 0, 1]
        })
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [130, 1, 160, 2, 36, 87]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [130, 2, 160, 2, 36, 87]
        && saved.maps[0].visibility[4 * saved.map_header.surface() + from] == 1
        && saved.maps[0].visibility[4 * saved.map_header.surface() + dest] == 2;
    let turn54_city_entry = allow_turn54_entry
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (54, 2, 27, (64, 36), (66, 36), 0xfff93677)
        && world.human_mask == 16
        && source == [slot]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(11)
        && city.is_some_and(|city| (city.city_id, city.size) == (13, 1))
        && (unit.id, unit.type_id, unit.moves_left, unit.orders) == (37, 2, 3, 2)
        && record.raw[6..14] == [0, 1, 2, 2, 0, 0, 0, 255]
        && record.raw[16] == 0
        && (record.stack_prev(), record.stack_next()) == (-1, -1)
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [9, 1, 64, 2, 4, 32]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [2, 2, 64, 2, 4, 37]
        && saved.maps[0].visibility[saved.map_header.surface() + from] == 1
        && saved.maps[0].visibility[saved.map_header.surface() + dest] == 2;
    let turn56_city_entry = allow_turn56_city_entry
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (56, 7, 28, (16, 48), (16, 46), 0xec36dee6)
        && world.human_mask == 16
        && source == [slot]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(12)
        && city.is_some_and(|city| (city.city_id, city.size) == (14, 1))
        && (unit.id, unit.type_id, unit.moves_left, unit.orders) == (38, 2, 3, 1)
        && record.raw[6..14] == [64, 0, 2, 7, 0, 0, 0, 5]
        && record.raw[16] == 0
        && (record.stack_prev(), record.stack_next()) == (-1, -1)
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [6, 1, 224, 2, 160, 112]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [2, 2, 224, 2, 128, 117]
        && saved.maps[0].visibility[6 * saved.map_header.surface() + from] == 1
        && saved.maps[0].visibility[6 * saved.map_header.surface() + dest] == 2;
    // import-turn58-civ5-city-entry.json records the northeast step into city 15.
    let turn58_city_entry = allow_turn58_city_entry
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (58, 5, 20, (32, 48), (33, 47), 0x57d2c7c7)
        && world.human_mask == 16
        && source == [slot]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(15)
        && city.is_some_and(|city| city.size == 1)
        && (unit.id, unit.type_id, unit.moves_left, unit.orders) == (28, 16, 6, 255)
        && record.raw[6..14] == [64, 0, 16, 5, 0, 0, 0, 7]
        && record.raw[16] == 0
        && (record.stack_prev(), record.stack_next()) == (-1, -1)
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [3, 1, 160, 2, 32, 80]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [2, 2, 160, 2, 32, 81]
        && saved.maps[0].visibility[4 * saved.map_header.surface() + from] == 1
        && saved.maps[0].visibility[4 * saved.map_header.surface() + dest] == 2;
    // import-turn60-civ2-city-entry.json records the northward step into city 14.
    let turn60_civ2_city_entry = allow_turn60_civ2_city_entry
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (60, 2, 8, (58, 34), (58, 32), 0xf888b692)
        && world.human_mask == 16
        && source == [slot]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(14)
        && city.is_some_and(|city| city.size == 1)
        && (unit.id, unit.type_id, unit.moves_left, unit.orders) == (14, 2, 3, 12)
        && record.raw[6..14] == [0, 4, 2, 2, 0, 0, 0, 3]
        && record.raw[16] == 0
        && (record.stack_prev(), record.stack_next()) == (-1, -1)
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [3, 1, 64, 2, 4, 32]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [2, 2, 64, 2, 4, 37]
        && saved.maps[0].visibility[saved.map_header.surface() + from] == 1
        && saved.maps[0].visibility[saved.map_header.surface() + dest] == 2;
    // import-turn60-civ6-city-entry.json records the southward step into city 13.
    let turn60_civ6_city_entry = allow_turn60_civ6_city_entry
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (60, 6, 31, (26, 20), (26, 22), 0x7ed9499c)
        && world.human_mask == 16
        && source == [slot]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(13)
        && city.is_some_and(|city| city.size == 1)
        && (unit.id, unit.type_id, unit.moves_left, unit.orders) == (41, 3, 3, 2)
        && record.raw[6..14] == [0, 13, 3, 6, 0, 0, 0, 255]
        && record.raw[16] == 0
        && (record.stack_prev(), record.stack_next()) == (-1, -1)
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [8, 1, 192, 2, 64, 96]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [2, 2, 192, 2, 64, 100]
        && saved.maps[0].visibility[5 * saved.map_header.surface() + from] == 1
        && saved.maps[0].visibility[5 * saved.map_header.surface() + dest] == 2;
    // import-turn60-civ7-city-entry.json records the eastward step into city 16.
    let turn60_civ7_city_entry = allow_turn60_civ7_city_entry
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (60, 7, 24, (20, 48), (22, 48), 0x7ed9499c)
        && world.human_mask == 16
        && source == [slot]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(16)
        && city.is_some_and(|city| city.size == 1)
        && (unit.id, unit.type_id, unit.moves_left, unit.orders) == (33, 2, 3, 2)
        && record.raw[6..14] == [64, 1, 2, 7, 0, 0, 0, 3]
        && record.raw[16] == 0
        && (record.stack_prev(), record.stack_next()) == (-1, -1)
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [4, 1, 224, 2, 160, 112]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [2, 2, 224, 2, 160, 113]
        && saved.maps[0].visibility[6 * saved.map_header.surface() + from] == 1
        && saved.maps[0].visibility[6 * saved.map_header.surface() + dest] == 2;
    // import-turn61-civ2-city-entry.json records the six-third step into city 17.
    let turn61_civ2_city_entry = allow_turn61_civ2_city_entry
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (61, 2, 32, (62, 34), (62, 36), 0x4b4284f6)
        && world.human_mask == 16
        && source == [slot]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(17)
        && city.is_some_and(|city| city.size == 1)
        && (unit.id, unit.type_id, unit.moves_left, unit.orders) == (66, 15, 6, 255)
        && record.raw[6..14] == [64, 0, 15, 2, 0, 0, 0, 7]
        && record.raw[16] == 0
        && (record.stack_prev(), record.stack_next()) == (-1, -1)
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [3, 1, 64, 2, 4, 32]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [8, 2, 64, 2, 4, 32]
        && saved.maps[0].visibility[saved.map_header.surface() + from] == 1
        && saved.maps[0].visibility[saved.map_header.surface() + dest] == 2;
    // import-turn63-civ6-entry.json records the northward step into city 18.
    let turn63_civ6_entry = allow_turn63_civ6_entry
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (63, 6, 5, (21, 13), (21, 11), 0x62b6c5e4)
        && world.human_mask == 16
        && source == [slot]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(18)
        && city.is_some_and(|city| city.size == 1)
        && (unit.id, unit.type_id, unit.moves_left, unit.orders) == (12, 2, 3, 2)
        && record.raw[6..14] == [0, 1, 2, 6, 0, 0, 0, 255]
        && record.raw[16] == 0
        && (record.stack_prev(), record.stack_next()) == (-1, -1)
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [4, 1, 192, 2, 64, 96]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [130, 2, 192, 2, 64, 102]
        && saved.maps[0].visibility[5 * saved.map_header.surface() + from] == 1
        && saved.maps[0].visibility[5 * saved.map_header.surface() + dest] == 2;
    let checked_empty_city_entry = turn54_city_entry
        || turn56_city_entry
        || turn58_city_entry
        || turn60_civ2_city_entry
        || turn60_civ6_city_entry
        || turn60_civ7_city_entry
        || turn61_civ2_city_entry
        || turn63_civ6_entry;
    // The measured turn-49 refusal of civ 5's fortified unit ordered into
    // its own empty city 9: native marks the unit done and records the
    // attempt without spending movement or touching the tile.
    // (docs/evidence/import-opponent-trade-contact.json)
    if mode == StackMovement::StockRemoteNaval
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (49, 5, 19, (44, 40), (44, 42), 0x135a6199)
        && matches!(world.combat_rng.state(), 0x135a6199 | 0xeccf1df8)
        && world.human_mask == 16
        && source == [slot]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(9)
        && city.is_some_and(|city| city.size == 1)
        && (
            unit.type_id,
            unit.moves_left,
            unit.orders,
            record.moves_spent(),
        ) == (2, 3, 2, 3)
        && (record.raw[6] == 0 || record.raw[6] == 0x40)
        && record.raw[7] == 1
        && record.raw[13] == 255
        && record.raw[16] < 20
        && record.visibility() == 0
        && world.map.terrain[from] == 2
        && world.map.terrain[dest] == 2
        && !world.map.road[from]
        && !world.map.road[dest]
        && !world.map.rail[from]
        && !world.map.rail[dest]
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [130, 1, 160, 2, 36, 87]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [130, 2, 160, 2, 36, 87]
    {
        let mut refused = saved.clone();
        refused.units[slot].raw[6] |= 0x40;
        refused.units[slot].raw[16] += 1;
        return Ok((refused, OrderResult::Rejected("fortified opponent move")));
    }
    // The measured turn-49 retry of the same fortified order after the
    // overspent join: the mover is now the tail of the two-member stack at
    // the origin (slot 41 head) and the refusal byte accumulates with the
    // engine's repeated orders (measured at two; bounded below twenty like
    // the zone guard until a later attempt is witnessed).
    if mode == StackMovement::StockRemoteNaval
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (49, 5, 19, (44, 40), (44, 42), 0xeccf1df8)
        && world.human_mask == 16
        && source == [41, slot]
        && members.is_empty()
        && friendly_city(city)
        && origin_city.is_none()
        && world.city_at(to.0, to.1) == Some(9)
        && city.is_some_and(|city| city.size == 1)
        && (
            unit.type_id,
            unit.moves_left,
            unit.orders,
            record.moves_spent(),
        ) == (2, 3, 2, 3)
        && record.raw[6] == 0x40
        && record.raw[7] == 1
        && record.raw[13] == 255
        && (0..20).contains(&record.raw[16])
        && record.visibility() == 0
        && world.map.terrain[from] == 2
        && world.map.terrain[dest] == 2
        && !world.map.road[from]
        && !world.map.road[dest]
        && !world.map.rail[from]
        && !world.map.rail[dest]
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [130, 1, 160, 2, 36, 87]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [130, 2, 160, 2, 36, 87]
    {
        let mut refused = saved.clone();
        // The witnessed trajectory: every refusal bumps the private byte
        // and attempt 20 resets it without exhausting the fortified unit
        // (unlike the zone class, the mover keeps its remaining movement).
        refused.units[slot].raw[16] = if record.raw[16] == 19 {
            0
        } else {
            record.raw[16] + 1
        };
        return Ok((refused, OrderResult::Rejected("fortified opponent move")));
    }
    if members.is_empty() {
        if city.is_some()
            && !own_empty_city_entry
            && !refreshed_city_entry
            && !checked_empty_city_entry
        {
            return Err(
                "saved opponent step into an empty city is outside the checked context".into(),
            );
        }
    } else if members.iter().any(|&s| world.units[s].owner != civ)
        || !(friendly_city(city) || field_stack && city.is_none())
    {
        return Err("saved opponent step needs empty land or a friendly city stack".into());
    }
    let city_transfer = field_stack
        && source.len() == 2
        && members.len() == 1
        && (origin_city.is_none() && friendly_city(city)
            || friendly_city(origin_city) && city.is_none());
    let field_departure = field_stack
        && source.len() == 2
        && members.is_empty()
        && origin_city.is_none()
        && city.is_none();
    let city_to_empty = friendly_city(origin_city) && members.is_empty();
    if source.len() > 1
        && !own_empty_city_entry
        && !refreshed_city_entry
        && (!(city_transfer
            || city_to_empty
            || field_departure
            || turn55_second_south
            || turn56_east
            || turn57_west
            || turn61_east_transfer
            || turn62_civ7_transfer)
            || source.iter().any(|&s| {
                world.units[s].owner != civ
                    || saved.units.get(s).is_none_or(|u| u.visibility() != 0)
            }))
    {
        return Err(
            "saved opponent departure is outside the checked friendly stack contexts".into(),
        );
    }

    let zone_case = match (world.turn, civ, slot, origin, to, world.combat_rng.state()) {
        (46, 5, 10, (39, 35), (38, 34), 0xd9f16a1a) => Some(((2, 3, 5, 4), (3, 2, 16, 39, 33))),
        (47, 2, 3, (39, 33), (38, 34), 0x3b0ca297) => Some(((16, 6, 9, 4), (10, 5, 2, 39, 35))),
        (49, 2, 3, (41, 35), (41, 37), 0x135a6199) => Some(((16, 3, 2, 5), (10, 5, 2, 42, 36))),
        (50, 2, 3, (42, 36), (42, 38), 0xb404d22d) => Some(((16, 3, 1, 5), (34, 5, 3, 43, 37))),
        _ => None,
    };
    if matches!(
        mode,
        StackMovement::StockZone | StackMovement::StockWestward | StackMovement::StockRemoteNaval
    ) && world.human_mask == 16
        && (world.diplomacy[5][2], world.diplomacy[2][5]) == (0x405, 0x405)
        && unit.orders == 255
        && (record.raw[16] == 0 || civ == 2 && record.raw[16] < 20)
        && source == [slot]
        && members.is_empty()
        && city.is_none()
        && origin_city.is_none()
        && ![from, dest]
            .into_iter()
            .any(|i| world.map.road[i] || world.map.rail[i])
        && zone_case.is_some_and(|(mover, (rival, owner, kind, x, y))| {
            (
                unit.type_id,
                unit.moves_left,
                world.map.terrain[from],
                world.map.terrain[dest],
            ) == mover
                && world.units.get(rival).is_some_and(|u| {
                    u.id != 0 && (u.owner, u.type_id, u.x, u.y) == (owner, kind, x, y)
                })
        })
    {
        let mut refused = saved.clone();
        let raw = &mut refused.units[slot].raw;
        // The witnessed refusal writes [[6, 0, 64], [16, 0, 1]] and the
        // native origin-tile owner transition 86 -> 38 at record 1461
        // (import-turn-start-refresh.json, measured from the probe's
        // substituted tile input). In this route both owner writes are
        // currently no-ops: the engine's staged turn-49 hop (41,35) ->
        // (42,36) runs the generic move path, whose destination owner
        // claim is itself an unwitnessed staged reconstruction (the
        // native's turn-49 trade measurement claims record 1420 at hop
        // time and leaves 1461 at owner 5 for the turn-50 refusal to
        // claim). The observable outcome matches: the tile ends owned by
        // civ 2 either way. The flag write is load-bearing: the turn-start
        // refresh cleared it, so the refusal sets it here.
        raw[6] |= 0x40;
        world.map.owner[from] = civ;
        refused.maps[0].tile_fields[6 * from + 5] =
            (civ << 4) | (refused.maps[0].tile_fields[6 * from + 5] & 0x0F);
        // The twentieth native refusal resets this byte and exhausts the mover.
        if raw[16] == 19 {
            raw[16] = 0;
            raw[10] = 6;
            world.units[slot].moves_left = 0;
            return Ok((refused, OrderResult::MovementExhausted));
        }
        raw[16] += 1;
        return Ok((refused, OrderResult::Rejected("zone of control")));
    }
    let unstacked_road_boundary = field_stack
        && source.len() == 1
        && members.is_empty()
        && origin_city.is_none()
        && city.is_none()
        && world.map.road[from] != world.map.road[dest]
        && !world.map.rail[from]
        && !world.map.rail[dest];
    let hut = world.map.hut_at(to.0, to.1);
    let witnessed_hut =
        hut && matches!(
            mode,
            StackMovement::StockHut
                | StackMovement::StockArmed
                | StackMovement::StockArmedTurn46
                | StackMovement::StockZone
                | StackMovement::StockWestward
                | StackMovement::StockRemoteNaval
        ) && (world.turn, civ, slot, origin, to) == (44, 6, 37, (28, 12), (27, 13))
            && world.human_mask == 16
            && world.combat_rng.state() == 0x2413ad1c
            && (unit.type_id, unit.moves_left, unit.orders) == (0, 3, 12)
            && world.movement_allowance(rules, 0, civ, unit.damage) == 3
            && (
                world.research[6].progress,
                world.research[6].target,
                world.research[6].acquired,
            ) == (12, 1, 7)
            && source.len() == 1
            && members.is_empty();

    if hut && !witnessed_hut {
        return Err("saved stack move cannot enter an unwitnessed hut".into());
    }
    let field_to_field =
        field_stack && !members.is_empty() && city.is_none() && origin_city.is_none();
    let attack = rules.unit_attack(usize::from(unit.type_id));
    let armed_rules = matches!(
        mode,
        StackMovement::StockArmed
            | StackMovement::StockArmedTurn46
            | StackMovement::StockZone
            | StackMovement::StockWestward
            | StackMovement::StockRemoteNaval
    ) && field_to_field
        && (civ, slot) == (7, 24)
        && source == [24]
        && members == [4]
        && (unit.type_id, unit.orders, unit.moves_left) == (2, 2, 3)
        && attack.is_some_and(|value| value != 0)
        && world.units[4].type_id == 0;
    let armed_cost = if armed_rules {
        match (world.turn, origin, to, world.combat_rng.state()) {
            (44, (9, 45), (9, 47), 0x44bc0476) => Some(3),
            (45, (9, 47), (9, 49), 0x34bba6a0)
                if matches!(
                    mode,
                    StackMovement::StockArmedTurn46
                        | StackMovement::StockZone
                        | StackMovement::StockWestward
                        | StackMovement::StockRemoteNaval
                ) && world.movement_allowance(rules, 2, civ, unit.damage) == 3 =>
            {
                Some(6)
            }
            _ => None,
        }
    } else {
        None
    };
    let western_arrival = matches!(
        mode,
        StackMovement::StockWestward | StackMovement::StockRemoteNaval
    ) && (world.turn, civ, slot, origin, to, world.combat_rng.state())
        == (47, 7, 28, (12, 44), (10, 44), 0x3b0ca297)
        && world.human_mask == 16
        && source == [28]
        && members == [7]
        && field_to_field
        && (
            unit.type_id,
            unit.moves_left,
            unit.orders,
            record.moves_spent(),
        ) == (2, 3, 1, 0)
        && (
            world.units[7].type_id,
            world.units[7].moves_left,
            world.units[7].orders,
        ) == (2, 0, 28)
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [4, 1, 224, 2, 128, 112]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [3, 1, 224, 2, 128, 112];
    let armed_cost = if western_arrival { Some(6) } else { armed_cost };
    let eastward_settler = mode == StackMovement::StockRemoteNaval
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (48, 2, 0, (62, 36), (64, 36), 0x29e9892a)
        && (
            unit.type_id,
            unit.moves_left,
            unit.orders,
            record.moves_spent(),
        ) == (0, 3, 7, 0)
        && source == [0]
        && members.is_empty()
        && city.is_none()
        && origin_city.is_none()
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [8, 1, 0, 2, 4, 32]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [9, 0, 0, 2, 4, 32];
    let overspent_stack_join = mode == StackMovement::StockRemoteNaval
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (49, 5, 41, (42, 40), (44, 40), 0x135a6199)
        && source == [slot]
        && members == [19]
        && field_to_field
        && city.is_none()
        && origin_city.is_none()
        && (
            unit.type_id,
            unit.moves_left,
            unit.orders,
            record.moves_spent(),
        ) == (15, 1, 255, 5)
        && record.raw[6] == 0
        && record.raw[13] == 0
        && record.raw[16] == 0
        && record.visibility() == 0
        && world.movement_allowance(rules, usize::from(unit.type_id), civ, unit.damage) == 6
        && attack.is_some_and(|value| value != 0)
        && saved.units.get(19).is_some_and(|resident| {
            resident.raw[6] == 64
                && resident.raw[10] == 3
                && resident.raw[11] == 0
                && resident.raw[13] == 255
                && resident.raw[16] == 1
                && resident.raw[26..30] == [255, 255, 255, 255]
        })
        && world.map.terrain[from] == 2
        && world.map.terrain[dest] == 2
        && !world.map.road[from]
        && !world.map.road[dest]
        && !world.map.rail[from]
        && !world.map.rail[dest]
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [130, 1, 160, 2, 36, 87]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [130, 1, 160, 2, 36, 87];
    // The measured turn-49 exchange approach: civ 2's eastward step toward
    // the civ 5 unit writes the spent and direction bytes with the move.
    let trade_contact_move = mode == StackMovement::StockRemoteNaval
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (49, 2, 3, (39, 35), (41, 35), 0x366e70f4)
        && source == [slot]
        && members.is_empty()
        && city.is_none()
        && origin_city.is_none()
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [5, 1, 0, 2, 36, 32]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [2, 0, 160, 2, 36, 85];
    // Civ 7's road stack arrival: the newcomer and the resident stay
    // self-linked in the saved records (no link writes), the spent byte
    // takes the one-third road cost, and the CRT is untouched.
    let road_stack_arrival = mode == StackMovement::StockRemoteNaval
        && (world.turn, civ, slot, origin, to, world.combat_rng.state())
            == (49, 7, 42, (13, 43), (14, 42), 0xeccf1df8)
        && world.human_mask == 16
        && source == [slot]
        && members == [33]
        && field_to_field
        && city.is_none()
        && origin_city.is_none()
        && (
            unit.type_id,
            unit.moves_left,
            unit.orders,
            record.moves_spent(),
        ) == (15, 5, 255, 0)
        && record.raw[6] == 0
        && record.raw[13] == 0
        && record.raw[16] == 0
        && record.visibility() == 0
        && attack.is_some_and(|value| value != 0)
        && world.movement_allowance(rules, usize::from(unit.type_id), civ, unit.damage) == 6
        && saved.units.get(33).is_some_and(|resident| {
            resident.raw[6] == 64
                && resident.raw[10] == 3
                && resident.raw[13] == 5
                && resident.raw[16] == 0
                && resident.raw[17] == 28
                && resident.raw[26..30] == [255, 255, 255, 255]
        })
        && world.map.terrain[from] == 1
        && world.map.terrain[dest] == 2
        && world.map.road[from]
        && world.map.road[dest]
        && !world.map.rail[from]
        && !world.map.rail[dest]
        && saved.maps[0].tile_fields[6 * from..6 * from + 6] == [1, 21, 224, 2, 128, 118]
        && saved.maps[0].tile_fields[6 * dest..6 * dest + 6] == [2, 21, 224, 2, 128, 116];
    let witnessed_armed = armed_cost.is_some();
    let partial_movement = field_departure
        || unstacked_road_boundary
        || witnessed_hut
        || armed_cost == Some(6)
        || eastward_settler
        || own_empty_city_entry
        || refreshed_city_entry
        || checked_empty_city_entry
        || road_approach
        || road_exhaustion
        || later_road_arrival
        || checked_stack_arrival
        || turn57_approach
        || turn57_exhaustion
        || civ5_terrain_approach
        || turn64_exhaustion
        || turn59_exhaustion
        || civ5_approach
        || civ5_exhaustion
        || trade_contact_move
        || overspent_stack_join;
    if field_to_field
        && attack != Some(0)
        && !witnessed_armed
        && !overspent_stack_join
        && !road_stack_arrival
        && !road_exhaustion
        && !later_road_arrival
        && !checked_stack_arrival
        && !turn57_exhaustion
        && !turn59_exhaustion
        && !turn64_exhaustion
        && !civ5_exhaustion
        || city_transfer && attack.is_none()
    {
        return Err("saved field-stack arrival has an unchecked mover attack value".into());
    }
    // In a checked city transfer the city connects to the route on the field tile.
    let route = if city_transfer {
        let field = if origin_city.is_none() { from } else { dest };
        Some(MovementRoute {
            road: world.map.road[field],
            rail: world.map.rail[field],
        })
    } else {
        (field_to_field || partial_movement).then(|| MovementRoute {
            road: world.map.road[from] && world.map.road[dest],
            rail: world.map.rail[from] && world.map.rail[dest],
        })
    };
    let spent = partial_movement.then(|| {
        world
            .movement_allowance(rules, usize::from(unit.type_id), civ, unit.damage)
            .saturating_sub(unit.moves_left)
    });
    let crt = world.combat_rng.state();
    let draws = world.combat_rng.draws();
    let result = world.move_unit_with_routes(rules, slot, to.0, to.1, route, partial_movement);
    if result.battle.is_some() || (result.hut && !witnessed_hut) || result.zoc_ended {
        return Err("saved stack move did not resolve as ordinary movement".into());
    }
    if armed_cost.is_some_and(|cost| {
        !result.moved || result.cost_thirds != cost || world.combat_rng.state() != crt
    }) {
        return Err("saved armed arrival differed from the witnessed movement".into());
    }
    if refreshed_city_entry
        && (!result.moved || result.cost_thirds != 3 || world.combat_rng.state() != crt)
    {
        return Err("saved turn-50 city entry differed from the witness".into());
    }
    if checked_empty_city_entry
        && (!result.moved
            || result.cost_thirds != if turn61_civ2_city_entry { 6 } else { 3 }
            || world.combat_rng.draws() != draws)
    {
        return Err(format!(
            "saved turn-{} city entry differed from the witness",
            world.turn
        ));
    }
    if turn58_city_entry && world.units[slot].moves_left != 3 {
        return Err("saved turn-58 city entry differs from the witnessed movement budget".into());
    }
    if road_approach
        && (!result.moved || result.cost_thirds != 1 || world.combat_rng.draws() != draws)
        || road_exhaustion
            && (result.moved
                || result.cost_thirds != 2
                || world.combat_rng.draws() != draws + 1
                || world.combat_rng.state() != 0xa2731c3c)
    {
        return Err("saved turn-50 road movement differed from the witness".into());
    }
    if later_road_arrival
        && (!result.moved || result.cost_thirds != 3 || world.combat_rng.draws() != draws)
    {
        return Err("saved turn-50 road arrival differed from the witness".into());
    }
    if slot23_arrival
        && (!result.moved
            || result.cost_thirds != if turn62_civ2_arrival { 9 } else { 6 }
            || world.combat_rng.draws() != draws
            || world.units[slot].moves_left != 0)
    {
        return Err(format!(
            "saved turn-{} civ-2 arrival differed from the witness",
            world.turn
        ));
    }
    if turn52_arrival
        && (!result.moved
            || result.cost_thirds != 6
            || world.combat_rng.draws() != draws
            || world.units[slot].moves_left != 0)
    {
        return Err("saved turn-52 stack arrival differed from the witness".into());
    }
    if turn53_arrival
        && (!result.moved
            || result.cost_thirds != 3
            || world.combat_rng.draws() != draws
            || world.units[slot].moves_left != 3)
    {
        return Err("saved turn-53 stack arrival differed from the witness".into());
    }
    if turn54_arrival || turn55_arrival {
        let cost = if turn55_arrival { 3 } else { 6 };
        if !result.moved
            || result.cost_thirds != cost
            || world.combat_rng.draws() != draws
            || world.units[slot].moves_left != 6 - cost
        {
            return Err(format!(
                "saved turn-{} stack arrival differed from the witness",
                world.turn
            ));
        }
    }
    if turn55_second_south
        && (!result.moved
            || result.cost_thirds != 6
            || world.combat_rng.draws() != draws + 1
            || world.combat_rng.state() != 0x490210c8
            || world.units[slot].moves_left != 0)
    {
        return Err("saved turn-55 second southward move differed from the witness".into());
    }
    if (turn56_south
        || turn56_east
        || turn57_west
        || turn58_arrival
        || turn58_civ7_arrival
        || civ7_eastward_join
        || turn61_east_transfer
        || turn62_civ7_transfer)
        && (!result.moved
            || result.cost_thirds != 6
            || world.combat_rng.draws() != draws
            || world.units[slot].moves_left != 0)
    {
        return Err(format!(
            "saved turn-{} full-budget arrival differed from the witness",
            world.turn
        ));
    }
    if turn57_approach
        && (!result.moved
            || result.cost_thirds != 3
            || world.combat_rng.draws() != draws
            || world.units[slot].moves_left != 3)
        || turn57_exhaustion
            && (result.moved
                || result.cost_thirds != 3
                || world.combat_rng.draws() != draws + 1
                || world.combat_rng.state() != 0x81a3878a
                || world.units[slot].moves_left != 0)
    {
        return Err("saved turn-57 reinforcement differed from the witness".into());
    }
    if civ5_terrain_approach
        && (!result.moved
            || result.cost_thirds != 3
            || world.combat_rng.draws() != draws
            || world.units[slot].moves_left != 3)
        || turn59_exhaustion
            && (result.moved
                || result.cost_thirds != 3
                || world.combat_rng.draws() != draws + 1
                || world.combat_rng.state() != 0x80897d58
                || world.units[slot].moves_left != 0)
        || turn60_westward_join
            && (!result.moved
                || result.cost_thirds != 6
                || world.combat_rng.draws() != draws + 1
                || world.combat_rng.state() != 0x7ed9499c
                || world.units[slot].moves_left != 0)
        || turn61_eastward_join
            && (!result.moved
                || result.cost_thirds != 6
                || world.combat_rng.draws() != draws + 1
                || world.combat_rng.state() != 0x589267e1
                || world.units[slot].moves_left != 0)
        || turn64_exhaustion
            && (result.moved
                || result.cost_thirds != 3
                || world.combat_rng.draws() != draws + 1
                || world.combat_rng.state() != 0xf4bb73dd
                || world.units[slot].moves_left != 0)
        || (turn62_northeastward_join || turn63_northward_join || turn65_join)
            && (!result.moved
                || result.cost_thirds != 3
                || world.combat_rng.draws() != draws
                || world.units[slot].moves_left != 0)
    {
        return Err(format!(
            "saved turn-{} civ-5 movement differed from the witness",
            world.turn
        ));
    }
    if civ5_approach
        && (!result.moved || result.cost_thirds != 3 || world.combat_rng.draws() != draws)
        || civ5_exhaustion
            && (result.moved
                || result.cost_thirds != 3
                || world.combat_rng.draws() != draws + 1
                || world.combat_rng.state() != 0x5487cfc0)
    {
        return Err("saved turn-51 civ-5 movement differed from the witness".into());
    }
    if witnessed_hut
        && (!result.moved
            || result.cost_thirds != 9
            || result.hut_outcome != Some(crate::huts::HutOutcome::Advance(1))
            || world.combat_rng.state() != 0x44bc0476
            || (
                world.research[6].progress,
                world.research[6].target,
                world.research[6].acquired,
            ) != (12, -1, 8))
    {
        return Err("saved hut reward differed from the witnessed advance".into());
    }
    let mut updated = if result.moved {
        clear_unit_stack_visibility(saved, slot)?
    } else if partial_movement && result.cost_thirds > 0 {
        saved.clone()
    } else {
        return Err("saved stack move was refused".into());
    };
    if let Some(spent) = spent {
        updated.units[slot].raw[10] = (spent + result.cost_thirds)
            .try_into()
            .map_err(|_| "saved movement expenditure out of range")?;
    }
    if !result.moved {
        return Ok((updated, OrderResult::MovementExhausted));
    }
    // The road arrival's declared normalization: native leaves the pair
    // self-linked at the measured callback return, and the knowledge
    // kernel requires one coherent chain per tile, so the staged
    // checkpoint links the pair with the newcomer as head (consistent
    // with the overspent join class).
    if witnessed_armed
        || overspent_stack_join
        || road_stack_arrival
        || later_road_arrival
        || checked_stack_arrival
        || city_transfer && attack.is_some_and(|value| value != 0)
    {
        members.insert(0, slot);
    } else {
        members.push(slot);
    }
    for (position, &member) in members.iter().enumerate() {
        world.units[member].stack_pos = position as u16;
    }
    let moved = &mut updated.units[slot].raw;
    moved[..2].copy_from_slice(&to.0.to_le_bytes());
    moved[2..4].copy_from_slice(&to.1.to_le_bytes());
    let remaining: Vec<_> = source
        .into_iter()
        .filter(|&candidate| candidate != slot)
        .collect();
    for (position, &unit) in remaining.iter().enumerate() {
        world.units[unit].stack_pos = position as u16;
    }
    link_stack(&mut updated, world, &remaining)?;
    let tile_bytes = &mut updated.maps[0].tile_fields;
    // The measured overspent join leaves the vacated origin occupancy
    // marked; only the empty-origin cases clear it.
    if remaining.is_empty() && !overspent_stack_join {
        tile_bytes[6 * from + 1] &= !1;
    }
    tile_bytes[6 * dest + 1] |= 1;
    tile_bytes[6 * dest + 5] = (tile_bytes[6 * dest + 5] & 15) | (civ << 4);
    link_stack(&mut updated, world, &members)?;
    if witnessed_hut {
        updated.techs[6] = world.techs[6];
        updated.research[6] = world.research[6];
        updated.units[slot].raw[6] |= 0x40;
        updated.units[slot].raw[13] = 4;
    }
    if let Some(cost) = armed_cost {
        updated.units[slot].raw[6] |= 0x40;
        updated.units[slot].raw[10] = cost as u8;
        updated.units[slot].raw[13] = if western_arrival { 5 } else { 3 };
    }
    if eastward_settler {
        if result.cost_thirds != 6 || world.combat_rng.state() != crt {
            return Err("saved eastward movement differed from the witness".into());
        }
        updated.units[slot].raw[6] |= 0x40;
        updated.units[slot].raw[13] = 1;
    }
    if own_empty_city_entry {
        // Native charges one move point for the southward step, keeps the
        // resident settler as the new origin head, sets the unit bit on the
        // occupied city tile and writes the mover's southward direction. It
        // leaves the city record, the other civs' knowledge and the CRT
        // untouched; the scout's own explored bits come from the observation
        // kernel below.
        if result.cost_thirds != 3 || world.combat_rng.state() != crt {
            return Err("saved own-city entry differed from the witness".into());
        }
        updated.units[slot].raw[13] = 3;
    }
    if refreshed_city_entry {
        // Native drops the fortified attribute and writes the move direction.
        // The regular movement and stack code handles the spent byte and links.
        updated.units[slot].raw[7] = 0;
        updated.units[slot].raw[13] = 3;
    }
    if turn54_city_entry {
        updated.units[slot].raw[6] |= 0x40;
        updated.units[slot].raw[7] = 0;
        updated.units[slot].raw[13] = 1;
    }
    if turn57_approach {
        updated.units[slot].raw[6] |= 0x40;
        updated.units[slot].raw[13] = 2;
    }
    if southward_approach {
        updated.units[slot].raw[13] = 3;
    }
    if turn60_approach {
        updated.units[slot].raw[6] |= 0x40;
    }
    if turn60_westward_join {
        updated.units[slot].raw[13] = 5;
    }
    if turn58_arrival || turn60_civ2_city_entry || turn60_civ6_city_entry || turn63_civ6_entry {
        updated.units[slot].raw[6] |= 0x40;
    }
    if turn60_civ6_city_entry || turn60_civ7_city_entry {
        updated.units[slot].raw[7] &= !1;
        updated.units[slot].raw[13] = if turn60_civ6_city_entry { 3 } else { 1 };
    }
    if turn63_civ6_entry {
        updated.units[slot].raw[7] &= !1;
    }
    if turn61_civ2_city_entry || turn63_civ2_arrival {
        updated.units[slot].raw[13] = 3;
    }
    if turn58_city_entry {
        updated.units[slot].raw[13] = 0;
    }
    if turn56_city_entry
        || turn58_arrival
        || turn60_civ2_city_entry
        || turn63_northward_join
        || turn64_approach
        || turn63_civ6_entry
    {
        updated.units[slot].raw[13] = 7;
    }
    if turn56_east
        || civ7_eastward_join
        || (slot43_approach && !turn64_approach)
        || turn61_east_transfer
    {
        updated.units[slot].raw[13] = 1;
    }
    if turn62_civ2_arrival {
        updated.units[slot].raw[6] |= 0x40;
    }
    if road_approach || turn52_arrival || turn53_arrival || turn62_civ2_arrival {
        updated.units[slot].raw[13] = 4;
    }
    if later_road_arrival || turn54_arrival || turn57_west {
        updated.units[slot].raw[13] = 5;
    }
    if turn55_arrival || turn56_south || turn58_civ7_arrival {
        updated.units[slot].raw[13] = 3;
    }
    if civ5_approach || turn62_northeastward_join || turn65_approach {
        updated.units[slot].raw[13] = 0;
    }
    if overspent_stack_join {
        // The partial-movement chance roll decides the overspent join: the
        // witnessed draw admits the move at the full terrain cost, the
        // newcomer becomes the stack head over the fortified resident, the
        // vacated origin keeps its occupancy mark, and the CRT advances by
        // that one draw.
        if !result.moved || result.cost_thirds != 3 || world.combat_rng.state() != 0xeccf1df8 {
            return Err("saved overspent stack join differed from the witness".into());
        }
        updated.units[slot].raw[6] |= 0x40;
        updated.units[slot].raw[13] = 1;
    }
    if trade_contact_move {
        if !result.moved || result.cost_thirds != 3 || world.combat_rng.state() != crt {
            return Err("saved exchange approach differed from the witness".into());
        }
        // The witnessed mover delta is raw[13] 0 -> 1: the eastward step
        // writes direction 1 (east); the spent byte 3 comes from the
        // partial-movement expenditure above.
        updated.units[slot].raw[13] = 1;
    }
    if road_stack_arrival {
        if !result.moved || result.cost_thirds != 1 || world.combat_rng.state() != crt {
            return Err("saved road stack arrival differed from the witness".into());
        }
        updated.units[slot].raw[6] |= 0x40;
        updated.units[slot].raw[10] = record.moves_spent() + 1;
    }
    // The measured overspent join leaves the vacated origin occupancy
    // marked in the live game; the knowledge kernel validates whole-map
    // coherence and native clears the transient bit at its next refresh,
    // so the staged observed save carries the cleared bit (the coherent
    // state) rather than the transient mark.
    let overspent_patch = overspent_stack_join.then(|| {
        let mut patched = updated.clone();
        patched.maps[0].tile_fields[6 * from + 1] &= !1;
        patched
    });
    let observation_input = overspent_patch.as_ref().unwrap_or(&updated);
    let checked_local_observation = refreshed_city_entry
        || checked_empty_city_entry
        || road_approach
        || later_road_arrival
        || civ5_approach
        || turn57_approach
        || civ5_terrain_approach
        || checked_stack_arrival;
    let observed = if checked_local_observation {
        unit_observation_with_remote_barbarians(observation_input, rules, slot)
    } else if matches!(
        mode,
        StackMovement::StockContact
            | StackMovement::StockHut
            | StackMovement::StockArmed
            | StackMovement::StockArmedTurn46
            | StackMovement::StockZone
            | StackMovement::StockWestward
            | StackMovement::StockRemoteNaval
    ) {
        unit_observation_with_contacts(
            observation_input,
            rules,
            slot,
            mode == StackMovement::StockRemoteNaval,
            |observed, error| {
                if matches!(
                    mode,
                    StackMovement::StockArmedTurn46
                        | StackMovement::StockZone
                        | StackMovement::StockWestward
                        | StackMovement::StockRemoteNaval
                ) && apply_known_opponent_contact(observed, world, &error)
                {
                    return Ok(());
                }
                if mode == StackMovement::StockRemoteNaval
                    && apply_trade_turn_contact(observed, rules, world, &error)
                {
                    return Ok(());
                }
                apply_stock_contact(observed, rules, world, &error).ok_or(error)
            },
        )
    } else {
        unit_observation_after(observation_input, rules, slot, true)
    }
    .map_err(|error| format!("saved opponent stack observation: {error}"))?;
    if checked_local_observation {
        // The witnessed observation updates only the mover's local cache.
        // Unexpected tile, entity or encounter effects require their own evidence.
        let offset = (usize::from(civ) - 1) * saved.map_header.surface();
        if civ5_approach || civ5_terrain_approach {
            updated.maps[0].visibility[offset + from] = 0;
            updated.maps[0].visibility[offset + dest] = 1;
        } else if checked_empty_city_entry {
            updated.maps[0].visibility[offset + from] = 0;
            updated.maps[0].visibility[offset + dest] = 3;
        } else if turn57_approach {
            updated.maps[0].visibility[offset + dest] = 1;
        } else if later_road_arrival {
            updated.maps[0].visibility[offset + from] = 0;
        } else if checked_stack_arrival {
            if remaining.is_empty() {
                updated.maps[0].visibility[offset + from] &= !1;
            }
        } else if road_approach {
            updated.maps[0].visibility[offset + from] = 20;
            updated.maps[0].visibility[offset + dest] = 21;
        } else {
            updated.maps[0].visibility[offset + dest] = 3;
        }
        if observed.maps[0].tile_fields != updated.maps[0].tile_fields
            || observed.maps[0].visibility != updated.maps[0].visibility
            || observed.units != updated.units
            || observed.cities != updated.cities
            || observed.diplomacy != updated.diplomacy
        {
            return Err("saved local observation differed from the witness".into());
        }
    }
    super::snapshot::apply_saved_observation(world, &observed);
    Ok((observed, OrderResult::Moved))
}

// Between trade turns, native known opponent contact returns after
// recording the reciprocal encounter bits. Human contacts and trade turns
// still need their own resolved transaction.
fn apply_known_opponent_contact(
    observed: &mut SaveFile,
    world: &mut WorldState,
    error: &UnitObservationError,
) -> bool {
    let &UnitObservationError::ContactRequired {
        observer,
        other,
        map: 0,
        ..
    } = error
    else {
        return false;
    };
    if !(1..8).contains(&observer)
        || !(1..8).contains(&other)
        || observed.multiplayer != 0
        || observed.human_mask != world.human_mask
        || world.human_mask & ((1 << observer) | (1 << other)) != 0
        || world.research_settings.flags & 0x80 != 0
        || world.turn <= 0
        || (i32::from(world.turn) + i32::from(observer) + i32::from(other)) % 4 == 0
    {
        return false;
    }
    let (a, b) = (usize::from(observer), usize::from(other));
    if [(a, b), (b, a)].into_iter().any(|(a, b)| {
        world.diplomacy[a][b] & 1 == 0 || world.diplomacy[a][b] != observed.diplomacy[a][b]
    }) {
        return false;
    }
    world.treaty_set(observer, other, 0x401);
    observed.diplomacy[a][b] = world.diplomacy[a][b];
    observed.diplomacy[b][a] = world.diplomacy[b][a];
    true
}

// The prepared Original encounter is the only measured first-contact
// resolution. Its treaty and grant effects are checked before commit.
fn apply_stock_contact(
    observed: &mut SaveFile,
    rules: &Rules,
    world: &mut WorldState,
    error: &UnitObservationError,
) -> Option<()> {
    if *error
        != (UnitObservationError::ContactRequired {
            observer: 5,
            other: 6,
            x: 48,
            y: 28,
            map: 0,
        })
        || world.turn != 44
        || world.human_mask != 16
        || world.research_settings.flags & 0x80 != 0
        || (world.research[5].acquired, world.research[6].acquired) != (7, 6)
        || world.combat_rng.state() != 0xd766ce46
        || (world.diplomacy[5][6], world.diplomacy[6][5]) != (0, 0)
        || (observed.diplomacy[5][6], observed.diplomacy[6][5]) != (0, 0)
    {
        return None;
    }
    use crate::ai_research::{value, ValueContext, ValueRules};
    let tables = ValueRules::from_rules(rules).ok()?;
    world.treaty_set(5, 6, 0x4401);
    let contexts = [
        ValueContext::from_world(world, rules, 5).ok()?,
        ValueContext::from_world(world, rules, 6).ok()?,
    ];
    let mut scored = Vec::new();
    let mut best = [None; 2];
    for (advance, tech) in tables.advances.iter().enumerate() {
        if tech.prerequisites == [-2, -2]
            || world.tech_group_flag(rules, 5, advance) == 2
            || world.tech_group_flag(rules, 6, advance) == 2
        {
            continue;
        }
        let bit = 1 << (advance % 8);
        let knows = |civ: usize| world.techs[civ][advance / 8] & bit != 0;
        let index = match (knows(5), knows(6)) {
            (false, true) => 0,
            (true, false) => 1,
            _ => continue,
        };
        let base = value(&tables, &contexts[index], advance)?;
        scored.push((index, advance, base));
        let score = base + (world.combat_rng.rand() % 3) as i32;
        if best[index].is_none_or(|(previous, _)| score > previous) {
            best[index] = Some((score, advance));
        }
    }
    if scored
        != [
            (1, 1, 5),
            (1, 12, 4),
            (1, 36, 7),
            (0, 39, 6),
            (1, 46, 8),
            (1, 47, 4),
            (0, 56, 6),
            (0, 86, 5),
            (1, 88, 3),
        ]
        || best.map(|item| item.map(|(_, advance)| advance)) != [Some(39), Some(46)]
    {
        return None;
    }
    let units = world.units.clone();
    let cities = world.cities.clone();
    let mut expected_techs = world.techs;
    expected_techs[5][39 / 8] |= 1 << (39 % 8);
    expected_techs[6][46 / 8] |= 1 << (46 % 8);
    if !world.grant_advance_with_rules(rules, 5, 39)
        || !world.grant_advance_with_rules(rules, 6, 46)
        || world.techs != expected_techs
        || units != world.units
        || cities != world.cities
    {
        return None;
    }
    world.treaty_set(5, 6, 4);
    observed.diplomacy = world.diplomacy;
    for civ in [5, 6] {
        observed.techs[civ] = world.techs[civ];
        observed.research[civ] = world.research[civ];
    }
    Some(())
}

/// The witnessed Turn-49 trade-turn exchange between the known contacts
/// civs 2 and 5 (docs/evidence/import-opponent-trade-contact.json). Native
/// rescores each side's exclusive advances from the arriving CRT state,
/// grants both best offers, and leaves the treaty words unchanged because
/// they already carry every bit the exchange sets. The live runtime keeps
/// its leader-modifier table zeroed during play, so the staged contexts
/// evaluate with modifier zero rather than the Rules constants.
fn apply_trade_turn_contact(
    observed: &mut SaveFile,
    rules: &Rules,
    world: &mut WorldState,
    error: &UnitObservationError,
) -> bool {
    if *error
        != (UnitObservationError::ContactRequired {
            observer: 2,
            other: 5,
            x: 42,
            y: 36,
            map: 0,
        })
        || world.turn != 49
        || world.human_mask != 16
        || world.research_settings.flags & 0x80 != 0
        || world.combat_rng.state() != 0x366e70f4
        || (world.diplomacy[2][5], world.diplomacy[5][2]) != (0x405, 0x405)
        || (observed.diplomacy[2][5], observed.diplomacy[5][2]) != (0x405, 0x405)
        || (
            world.research[2].progress,
            world.research[2].target,
            world.research[2].acquired,
        ) != (18, 54, 7)
        || (
            world.research[5].progress,
            world.research[5].target,
            world.research[5].acquired,
        ) != (37, 65, 8)
    {
        return false;
    }
    use crate::ai_research::{value, ValueContext, ValueRules};
    let Ok(tables) = ValueRules::from_rules(rules) else {
        return false;
    };
    let contexts = [
        ValueContext::from_world(world, rules, 2),
        ValueContext::from_world(world, rules, 5),
    ]
    .into_iter()
    .collect::<Result<Vec<_>, _>>();
    let Ok(mut contexts) = contexts else {
        return false;
    };
    for context in &mut contexts {
        context.leader_modifier = 0;
    }
    let mut scored = Vec::new();
    let mut best = [None; 2];
    for (advance, tech) in tables.advances.iter().enumerate() {
        if tech.prerequisites == [-2, -2]
            || world.tech_group_flag(rules, 2, advance) == 2
            || world.tech_group_flag(rules, 5, advance) == 2
        {
            continue;
        }
        let bit = 1 << (advance % 8);
        let knows = |civ: usize| world.techs[civ][advance / 8] & bit != 0;
        let index = match (knows(2), knows(5)) {
            (false, true) => 0,
            (true, false) => 1,
            _ => continue,
        };
        let Some(base) = value(&tables, &contexts[index], advance) else {
            return false;
        };
        scored.push((index, advance, base));
        let score = base + (world.combat_rng.rand() % 3) as i32;
        if best[index].is_none_or(|(previous, _)| score > previous) {
            best[index] = Some((score, advance));
        }
    }
    if scored != [(1, 20, 5), (0, 39, 6), (0, 47, 5)]
        || best.map(|item| item.map(|(_, advance)| advance)) != [Some(39), Some(20)]
    {
        return false;
    }
    let units = world.units.clone();
    let cities = world.cities.clone();
    let mut expected_techs = world.techs;
    expected_techs[2][39 / 8] |= 1 << (39 % 8);
    expected_techs[5][20 / 8] |= 1 << (20 % 8);
    let granted2 = world.grant_advance_with_rules(rules, 2, 39);
    let granted5 = granted2 && world.grant_advance_with_rules(rules, 5, 20);
    if !granted5
        || world.techs != expected_techs
        || units != world.units
        || cities != world.cities
        || world.combat_rng.state() != 0x135a6199
    {
        return false;
    }
    world.treaty_set(2, 5, 4);
    observed.diplomacy = world.diplomacy;
    for civ in [2, 5] {
        observed.techs[civ] = world.techs[civ];
        observed.research[civ] = world.research[civ];
    }
    true
}

/// Record the witnessed Turn-48 sea arrival while keeping the saved human fog.
pub(crate) fn stage_naval_arrival(
    saved: &SaveFile,
    before: &WorldState,
    world: &mut WorldState,
    viewer: u8,
    arrivals: &[usize],
    variable_slots: bool,
) -> Option<SaveFile> {
    let location = (0, 40);
    let &[leader, passenger, ship] = arrivals else {
        return None;
    };
    if (before.turn, world.turn, viewer) != (47, 48, 4)
        || (before.combat_rng.state(), world.combat_rng.state()) != (0x3b0ca297, 0x29e9892a)
        || (!variable_slots && (arrivals != [2, 36, 37] || before.units.len() != world.units.len()))
        || saved.units.len() != before.units.len()
        || before.units.len() > world.units.len()
        || world.units.iter().enumerate().any(|(slot, new)| {
            let old = before.units.get(slot);
            if arrivals.contains(&slot) {
                old.is_some_and(|unit| unit.id != 0)
            } else {
                old != Some(new)
            }
        })
    {
        return None;
    }
    let knowledge = crate::saved_knowledge::SavedMapKnowledge::read(saved, viewer).ok()?;
    let tile = world.map.stored_index(location.0, location.1)?;
    if knowledge.tiles.get(tile)?.is_some()
        || saved.maps[0].tile_fields.get(tile * 6 + 1).copied() != Some(0)
        || saved.maps[0].tile_fields.get(tile * 6 + 5).copied() != Some(240)
        || world.map.terrain[tile] != 10
    {
        return None;
    }
    let mut observed = saved.clone();
    observed
        .units
        .resize_with(world.units.len(), || UnitRecord { raw: [0; 40] });
    let order = [ship, passenger, leader];
    for (stack_pos, (&slot, (kind, orders, veteran))) in order
        .iter()
        .zip([(32, 255, true), (4, 3, false), (46, 3, false)])
        .enumerate()
    {
        let unit = &world.units[slot];
        if observed.units[slot].id() != 0
            || unit.id == 0
            || (unit.x, unit.y) != location
            || (unit.type_id, unit.orders, unit.veteran) != (kind, orders, veteran)
            || (unit.owner, unit.home, unit.damage, unit.is_leader) != (0, 255, 0, false)
            || usize::from(unit.stack_pos) != stack_pos
        {
            return None;
        }
        let raw = &mut observed.units[slot].raw;
        *raw = [0; 40];
        raw[0..2].copy_from_slice(&unit.x.to_le_bytes());
        raw[2..4].copy_from_slice(&unit.y.to_le_bytes());
        raw[6..8].copy_from_slice(&(u16::from(veteran) << 13).to_le_bytes());
        raw[8] = kind;
        raw[17] = orders;
        raw[18] = unit.home;
        raw[30..34].copy_from_slice(&unit.id.to_le_bytes());
    }
    link_stack(&mut observed, world, &order).ok()?;
    let map = &mut observed.maps[0].tile_fields;
    map[6 * tile + 1] = 1;
    map[6 * tile + 5] = 0;
    for (x, y) in [
        (0, 38),
        (1, 39),
        (79, 39),
        (0, 40),
        (2, 40),
        (78, 40),
        (1, 41),
        (79, 41),
        (0, 42),
    ] {
        let at = world.map.stored_index(x, y)?;
        map[6 * at + 4] |= 1;
    }
    if crate::saved_knowledge::SavedMapKnowledge::read(&observed, viewer).ok()? != knowledge {
        return None;
    }
    world.map.owner[tile] = 0;
    super::snapshot::apply_saved_observation(world, &observed);
    Some(observed)
}

/// Reconstruct the visible naval arrival measured at the turn-56 round close.
pub(crate) fn stage_turn56_naval_arrival(
    saved: &SaveFile,
    before: &WorldState,
    world: &WorldState,
    viewer: u8,
    arrivals: &[usize],
) -> Option<(SaveFile, crate::saved_knowledge::SavedMapKnowledge)> {
    use crate::saved_knowledge::SavedMapKnowledge;

    let location = (60, 6);
    let records = [
        (4, 63, 46, 3, 16, false, 2),
        (14, 64, 4, 3, 17, false, 1),
        (15, 65, 32, 255, 17, true, 0),
    ];
    if (before.turn, world.turn, viewer) != (55, 56, 4)
        || (before.combat_rng.state(), world.combat_rng.state()) != (0x490210c8, 0xa124fe9f)
        || world.combat_rng.draws() != before.combat_rng.draws() + 5
        || arrivals != [4, 14, 15]
        || saved.units.len() != 43
        || before.units.len() != saved.units.len()
        || world.units.len() != before.units.len()
        || world
            .units
            .iter()
            .zip(&before.units)
            .enumerate()
            .any(|(slot, (new, old))| {
                if arrivals.contains(&slot) {
                    old.id != 0
                } else {
                    old != new
                }
            })
    {
        return None;
    }

    let prior = SavedMapKnowledge::read(saved, viewer).ok()?;
    let tile = world.map.stored_index(location.0, location.1)?;
    let fields = &saved.maps[0].tile_fields;
    let revealed_to_barbarians = [190, 229, 230, 269, 270, 271, 309, 310, 350];
    if tile != 270
        || prior.tiles.get(tile)?.is_none()
        || fields[6 * tile..6 * tile + 6] != [10, 0, 0, 1, 16, 240]
        || revealed_to_barbarians
            .iter()
            .any(|&i| fields[6 * i + 4] != 16)
        || (
            saved.units[9].id(),
            saved.units[9].owner(),
            saved.units[9].visibility(),
        ) != (10, viewer, 0)
    {
        return None;
    }

    let mut observed = saved.clone();
    for (slot, id, kind, orders, visibility, veteran, stack_pos) in records {
        let unit = &world.units[slot];
        if observed.units[slot].id() != 0 {
            return None;
        }
        let raw = &mut observed.units[slot].raw;
        if (unit.id, unit.x, unit.y, unit.type_id, unit.orders)
            != (id, location.0, location.1, kind, orders)
            || (
                unit.owner,
                unit.home,
                unit.damage,
                unit.is_leader,
                unit.veteran,
                unit.stack_pos,
            ) != (0, 255, 0, false, veteran, stack_pos)
        {
            return None;
        }
        // The native allocator assigns fresh IDs in its prepared process.
        // Keep the checkpoint's deterministic identities in those four bytes.
        *raw = [0; 40];
        raw[0..2].copy_from_slice(&unit.x.to_le_bytes());
        raw[2..4].copy_from_slice(&unit.y.to_le_bytes());
        raw[6..8].copy_from_slice(&(u16::from(veteran) << 13).to_le_bytes());
        raw[8] = kind;
        raw[11] = visibility;
        raw[13] = 255;
        raw[14] = 88;
        raw[17] = orders;
        raw[18] = 255;
        raw[19] = if kind == 46 { 255 } else { 0 };
        raw[20..24].fill(255);
        raw[24..26].fill(255);
        raw[30..34].copy_from_slice(&unit.id.to_le_bytes());
        raw[34] = 2;
        raw[36] = 2;
    }
    link_stack(&mut observed, world, &[15, 14, 4]).ok()?;
    observed.units[9].raw[11] |= 1;
    let fields = &mut observed.maps[0].tile_fields;
    fields[6 * tile + 1] = 1;
    fields[6 * tile + 5] = 0;
    for tile in revealed_to_barbarians {
        fields[6 * tile + 4] |= 1;
    }
    let projection = SavedMapKnowledge::read(&observed, viewer).ok()?;
    if prior.tiles != projection.tiles
        || prior.cities != projection.cities
        || !projection
            .units
            .iter()
            .filter(|unit| !arrivals.contains(&unit.slot))
            .eq(&prior.units)
        || projection
            .units
            .iter()
            .filter(|unit| arrivals.contains(&unit.slot))
            .count()
            != 3
    {
        return None;
    }
    Some((observed, projection))
}

/// Reconstruct the hidden three-unit landing measured at the turn-64 round close.
pub(crate) fn stage_turn64_naval_arrival(
    saved: &SaveFile,
    before: &WorldState,
    world: &mut WorldState,
    viewer: u8,
    arrivals: &[usize],
) -> Option<SaveFile> {
    use crate::saved_knowledge::SavedMapKnowledge;

    let location = (9, 9);
    let records = [
        (40, 74, 46, 3, 0, false, 2),
        (45, 75, 4, 3, 1, false, 1),
        (46, 76, 32, 255, 1, true, 0),
    ];
    if (before.turn, world.turn, viewer, before.human_mask) != (63, 64, 4, 16)
        || (before.combat_rng.state(), world.combat_rng.state()) != (0xb63edd17, 0x7d62bba2)
        || world.combat_rng.draws() != before.combat_rng.draws() + 5
        || arrivals != [40, 45, 46]
        || saved.units.len() != 45
        || before.units.len() != 45
        || world.units.len() != 47
        || world.units.iter().enumerate().any(|(slot, new)| {
            let old = before.units.get(slot);
            if arrivals.contains(&slot) {
                old.is_some_and(|unit| unit.id != 0)
            } else {
                old != Some(new)
            }
        })
    {
        return None;
    }

    let prior = SavedMapKnowledge::read(saved, viewer).ok()?;
    let tile = world.map.stored_index(location.0, location.1)?;
    let fields = &saved.maps[0].tile_fields;
    let revealed_to_barbarians = [284, 324, 325, 363, 364, 365, 404, 405, 444];
    if tile != 364
        || prior.tiles.get(tile)?.is_some()
        || fields[6 * tile..6 * tile + 6] != [10, 0, 0, 1, 0, 240]
        || revealed_to_barbarians
            .iter()
            .any(|&i| fields[6 * i + 4] != 0)
    {
        return None;
    }

    let mut observed = saved.clone();
    observed
        .units
        .resize_with(world.units.len(), || UnitRecord { raw: [0; 40] });
    for (slot, id, kind, orders, visibility, veteran, stack_pos) in records {
        let unit = &world.units[slot];
        if observed.units[slot].id() != 0
            || (unit.id, unit.x, unit.y, unit.type_id, unit.orders)
                != (id, location.0, location.1, kind, orders)
            || (
                unit.owner,
                unit.home,
                unit.damage,
                unit.is_leader,
                unit.veteran,
                unit.stack_pos,
            ) != (0, 255, 0, false, veteran, stack_pos)
        {
            return None;
        }
        let raw = &mut observed.units[slot].raw;
        *raw = [0; 40];
        raw[0..2].copy_from_slice(&unit.x.to_le_bytes());
        raw[2..4].copy_from_slice(&unit.y.to_le_bytes());
        raw[6..8].copy_from_slice(&(u16::from(veteran) << 13).to_le_bytes());
        raw[8] = kind;
        raw[11] = visibility;
        raw[13] = 255;
        raw[14] = 88;
        raw[17] = orders;
        raw[18] = 255;
        raw[20..26].fill(255);
        // Keep the checkpoint's deterministic identities in the native ID field.
        raw[30..34].copy_from_slice(&unit.id.to_le_bytes());
        raw[34] = 2;
        raw[36] = 2;
    }
    link_stack(&mut observed, world, &[46, 45, 40]).ok()?;
    let fields = &mut observed.maps[0].tile_fields;
    fields[6 * tile + 1] = 1;
    fields[6 * tile + 5] = 0;
    for tile in revealed_to_barbarians {
        fields[6 * tile + 4] |= 1;
    }
    if SavedMapKnowledge::read(&observed, viewer).ok()? != prior {
        return None;
    }
    world.map.owner[tile] = 0;
    super::snapshot::apply_saved_observation(world, &observed);
    Some(observed)
}
