//! E2 campaign inputs and replay through the E1 driver. The native oracle owns the expected rows.

use super::{config, rules, Bytes, NativeAi, UnitMemory, WorldState};
use crate::campaign::{AiPolicy, Campaign};
use crate::rng::GameRng;
use crate::unit_orders::SENTRY;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::env;
use std::fs::File;
use std::io::{BufWriter, Write};
use tot_kit::Rules;

const SEEDS: u32 = 8;
const PER_SEED: usize = 250;
const FIRST_ROUND: u32 = 20;
const LAST_ROUND: u32 = 158;
const SNAPSHOT_INTERVAL: usize = 6;
const VECTORS: &str = include_str!("../../../../../docs/evidence/ai-land-whole-vectors.txt");

thread_local! {
    static DRAWS: RefCell<Option<Vec<[i32; 3]>>> = const { RefCell::new(None) };
}

pub(in crate::native_ai) fn record_draw(low: i32, high: i32, value: i32) {
    DRAWS.with_borrow_mut(|draws| {
        if let Some(draws) = draws {
            draws.push([low, high, value]);
        }
    });
}

fn campaign_worlds(seed: u32, rules: &Rules) -> Vec<(WorldState, Vec<usize>)> {
    let mut worlds = campaign_candidates(
        seed,
        rules,
        (FIRST_ROUND..=LAST_ROUND).step_by(SNAPSHOT_INTERVAL),
        |rules, kind| {
            WorldState::native_kind(rules, kind)
                && matches!(rules.unit_role(usize::from(kind)), Some(0 | 1))
        },
    );
    sample_slots(worlds.iter_mut().map(|(_, slots)| slots), PER_SEED);
    worlds
}

pub(super) fn campaign_candidates(
    seed: u32,
    rules: &Rules,
    rounds: impl IntoIterator<Item = u32>,
    selects_type: fn(&Rules, u8) -> bool,
) -> Vec<(WorldState, Vec<usize>)> {
    let mut config = config(seed);
    config.difficulty = ((seed - 1) % 6) as u8;
    let mut campaign = Campaign::with_policy(config, rules.clone(), AiPolicy::BuiltIn1).unwrap();
    let mut worlds = Vec::new();
    for round in rounds {
        campaign.advance(round - campaign.rounds()).unwrap();
        if campaign.rounds() != round {
            break;
        }
        let mut world = campaign.game.world.clone();
        let mask = world.ai_state.alive_mask;
        for civ in 1..8 {
            if mask & (1 << civ) != 0 {
                // These recorded snapshots preceded runtime Settlers. Keep the strategy
                // pass's admission for the fixture projection as it was when they were made.
                super::begin_untalked(&mut world, rules, civ, |kind| {
                    WorldState::native_kind(rules, kind)
                        && rules.unit_domain(usize::from(kind)) == Some(0)
                        && matches!(rules.unit_role(usize::from(kind)), Some(0 | 1 | 6 | 7))
                });
            }
        }
        let slots: Vec<_> = world
            .units
            .iter()
            .enumerate()
            .filter(|&(slot, u)| {
                u.owner != 0
                    && world.can_act(slot)
                    && world.map.terrain_at(u.x, u.y) != Some(10)
                    && selects_type(rules, u.type_id)
            })
            .map(|(slot, _)| slot)
            .collect();
        worlds.push((world, slots));
    }
    worlds
}

pub(super) fn sample_slots<'a>(slots: impl Iterator<Item = &'a mut Vec<usize>>, count: usize) {
    let slots: Vec<_> = slots.collect();
    let candidates: usize = slots.iter().map(|slots| slots.len()).sum();
    assert!(candidates >= count, "only {candidates} candidate slots");
    // Uniformly sample slots across the ordered snapshots before running either implementation.
    let mut index = 0;
    let mut selected = (0..count).map(|i| i * candidates / count).peekable();
    for slots in slots {
        slots.retain(|_| {
            let keep = selected.next_if_eq(&index).is_some();
            index += 1;
            keep
        });
    }
}

fn memory(w: &WorldState, ai: &NativeAi, unit: usize) -> UnitMemory {
    let id = w.units[unit].id;
    ai.units
        .get(unit)
        .copied()
        .filter(|m| m.id == id)
        .unwrap_or_else(|| UnitMemory::new(id))
}

pub(super) fn flags(w: &WorldState, ai: &NativeAi, slot: usize) -> u16 {
    let unit = &w.units[slot];
    memory(w, ai, slot).flags
        | (u16::from(unit.veteran) * 0x2000)
        | (u16::from(unit.moved) * 0x40)
        | (u16::from(unit.paradropped) * 0x10)
        | (u16::from(unit.automated) * 0x8000)
}

pub(super) fn dest(w: &WorldState, slot: usize) -> (i16, i16) {
    let u = &w.units[slot];
    match (u.orders, u.carrier) {
        (SENTRY, Some(ship)) => (ship as i16, -1),
        _ => u.goto.map_or((-1, -1), |(x, y)| (x as i16, y as i16)),
    }
}

pub(super) fn csv(values: impl IntoIterator<Item = impl ToString>) -> String {
    values
        .into_iter()
        .map(|v| v.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

fn key(seed: u32, w: &WorldState, slot: usize) -> String {
    format!("{seed}/{}:{slot}", w.turn)
}

pub(super) fn note_bytes(notes: &[crate::ai_ferry::AiSlot]) -> Vec<u8> {
    notes
        .iter()
        .flat_map(|note| {
            [note.x, note.y, note.map]
                .map(i16::to_le_bytes)
                .into_iter()
                .flatten()
                .chain([note.kind as u8, note.value as u8])
        })
        .collect()
}

// The export contains data overlays only. It goes to a scratch file and is never retained.
pub(super) fn overlay(out: &mut impl Write, address: u32, bytes: &[u8]) {
    if !bytes.is_empty() {
        write!(out, "{address:x} ").unwrap();
        for byte in bytes {
            write!(out, "{byte:02x}").unwrap();
        }
        writeln!(out).unwrap();
    }
}

pub(super) struct Image(pub(super) Vec<u8>);

impl Image {
    fn new(size: usize) -> Self {
        Self(vec![0; size])
    }

    fn set(&mut self, offset: usize, bytes: impl AsRef<[u8]>) {
        let bytes = bytes.as_ref();
        self.0[offset..offset + bytes.len()].copy_from_slice(bytes);
    }
}

/// The records of the tiles and of the units, with their stacks.
pub(super) fn records(w: &WorldState, rules: &Rules) -> (Image, Image) {
    let ai = w.native_ai.as_ref().unwrap();
    let map = &w.map;
    let (tiles, slot_count) = (map.terrain.len(), w.units.len());
    let mut tile_records = Image::new(tiles * 6);
    for tile in 0..tiles {
        tile_records.set(
            6 * tile,
            [
                map.terrain[tile]
                    | (u8::from(map.river[tile]) << 7)
                    | (u8::from(map.special[tile]) << 6),
                (map.improvements[tile] & !1)
                    | (u8::from(map.road[tile]) << 4)
                    | (u8::from(map.rail[tile]) << 5),
                map.site_bits[tile] << 5,
                map.landmass[tile],
                map.visible[tile],
                map.owner[tile] << 4 | map.fertility[tile],
            ],
        );
    }

    let mut stacks = BTreeMap::<usize, Vec<(u16, usize)>>::new();
    for (slot, u) in w.units.iter().enumerate().filter(|(_, u)| u.id != 0) {
        let tile = map
            .stored_index(u.x, u.y)
            .expect("live unit on the surface");
        tile_records.0[6 * tile + 1] |= 1;
        stacks.entry(tile).or_default().push((u.stack_pos, slot));
    }
    let mut units = Image::new(slot_count * 40);
    for slot in 0..slot_count {
        if w.units[slot].id == 0 {
            units.set(slot * 40, [255; 4]);
        }
    }
    for stack in stacks.values_mut() {
        stack.sort_unstable();
        for (i, &(_, slot)) in stack.iter().enumerate() {
            let u = &w.units[slot];
            let mem = memory(w, ai, slot);
            let base = slot * 40;
            let (x, y) = dest(w, slot);
            units.set(base, u.x.to_le_bytes());
            units.set(base + 2, u.y.to_le_bytes());
            units.set(base + 6, flags(w, ai, slot).to_le_bytes());
            units.set(
                base + 8,
                [
                    u.type_id,
                    u.owner,
                    w.movement_spent(rules, slot).1,
                    w.noticed_by(rules, slot),
                    u.damage,
                    mem.step,
                    mem.mission,
                    u.work,
                    mem.wait,
                    u.orders,
                    u.home as u8,
                ],
            );
            units.set(base + 0x14, x.to_le_bytes());
            units.set(base + 0x16, y.to_le_bytes());
            for (off, link) in [
                (0x1a, i.checked_sub(1).and_then(|j| stack.get(j))),
                (0x1c, stack.get(i + 1)),
            ] {
                units.set(
                    base + off,
                    link.map_or(-1, |&(_, s)| s as i16).to_le_bytes(),
                );
            }
            units.set(base + 0x1e, u.id.to_le_bytes());
        }
    }
    (tile_records, units)
}

pub(super) fn export_world(out: &mut impl Write, w: &WorldState, rules: &Rules) {
    let ai = w.native_ai.as_ref().unwrap();
    let map = &w.map;
    let tiles = map.terrain.len();
    let slot_count = w.units.len();
    let (tile_records, units) = records(w, rules);
    assert!(slot_count <= 2048 && w.cities.len() <= 255 && tiles * 6 <= 0x10000);

    let mut city_records = Image::new(w.cities.len() * 92);
    for (slot, city) in w.cities.iter().enumerate().filter(|(_, c)| c.city_id != 0) {
        let base = slot * 92;
        city_records.set(base, city.x.to_le_bytes());
        city_records.set(base + 2, city.y.to_le_bytes());
        city_records.set(base + 4, city.map_id.to_le_bytes());
        city_records.set(base + 6, city.flags.to_le_bytes());
        city_records.set(
            base + 10,
            [city.owner as u8, city.size as u8, city.original_owner],
        );
        city_records.set(base + 14, [city.known_to]);
        city_records.set(base + 15, city.known_sizes);
        city_records.set(base + 0x32, city.worked.to_le_bytes());
        city_records.set(base + 0x36, city.buildings);
        city_records.set(base + 0x3b, [city.building as u8, city.route_count as u8]);
        for (i, partner) in city.route_partners.iter().enumerate() {
            city_records.set(base + 0x46 + 2 * i, partner.to_le_bytes());
        }
        city_records.set(base + 0x56, city.city_id.to_le_bytes());
    }
    overlay(out, 0x5fd150, &city_records.0);

    overlay(out, 0x200000, &tile_records.0);
    overlay(out, 0x607c58, &units.0);

    for (address, value) in [
        (0x607638, w.game_flags),
        (0x607640, w.research_settings.flags),
        (0x607648, w.turn as u16),
        (0x607660, slot_count as u16),
        (0x607666, slot_count as u16),
        (0x607668, w.cities.len() as u16),
        (0x6705a0, (map.stored_w * 2) as u16),
        (0x6705a2, map.stored_h as u16),
        (0x6705a4, tiles as u16),
        (0x6705a8, map.resource_seed),
        (0x5f5e50, w.ai_state.scenario_flags.unwrap_or_default()),
    ] {
        overlay(out, address, &value.to_le_bytes());
    }
    overlay(out, 0x5deaa8, &0x200000u32.to_le_bytes());
    overlay(
        out,
        0x607658,
        &[w.difficulty, 0, w.ai_state.alive_mask, w.human_mask],
    );
    overlay(out, 0x607772, &w.ai_state.power_ranks);
    overlay(out, 0x60777a, &w.power_order);
    overlay(out, 0x5f5eb8, &[crate::movement::road_steps(rules) as u8]);
    overlay(out, 0x5f5ed6, &[u8::from(map.huts_enabled)]);
    overlay(out, 0x607736, &w.wonders.map(i16::to_le_bytes).concat());
    overlay(out, 0x5dd53c, &ai.rng.state().to_le_bytes());

    let mut regions = Image::new(40 * 256);
    for region in 0..256 {
        let size = map.landmass_sizes.get(region).copied().unwrap_or_default();
        let value = map.landmass_values.get(region).copied().unwrap_or_default();
        let fertile = map.fertile_land.get(region).copied().unwrap_or_default();
        regions.set(40 * region, size.to_le_bytes());
        regions.set(40 * region + 2, fertile.to_le_bytes());
        regions.set(40 * region + 4, value.to_le_bytes());
    }
    overlay(out, 0x61bca8, &regions.0);

    let mut knowledge = [0; 104];
    for civ in 0..8 {
        for (tech, mask) in knowledge.iter_mut().enumerate() {
            *mask |= ((w.techs[civ][tech / 8] >> (tech % 8)) & 1) << civ;
        }
        let a = &w.ai_state;
        let base = 3348 * civ as u32;
        let mut record = Image::new(3348);
        record.set(0, a.civ_flags[civ].to_le_bytes());
        record.set(0x1d, [w.governments[civ]]);
        record.set(0x26, [a.reputation[civ]]);
        record.set(0x28, w.diplomacy[civ].map(u32::to_le_bytes).concat());
        record.set(0x48, a.attitudes[civ]);
        record.set(0x50, ai.plans[civ].pair.map(|v| v as u8));
        record.set(0x60, w.techs[civ]);
        record.set(0x70, w.city_counts[civ].to_le_bytes());
        record.set(0x5d0, a.city_landmasses[civ]);
        record.set(0x6d0, ai.tables[civ].sizes);
        record.set(0x7d0, ai.tables[civ].caravans);
        record.set(0x8d0, a.landmass_flags[civ]);
        record.set(0x9d0, ai.tables[civ].policy);
        record.set(0xb12, note_bytes(&ai.tables[civ].notes));
        record.set(0xc92, note_bytes(&ai.plans[civ].notes));
        overlay(out, 0x5f68a0 + base, &record.0);
        if civ != 0 {
            let address = 0x300000u32 + (civ * tiles) as u32;
            overlay(out, 0x5dead0 + 4 * civ as u32, &address.to_le_bytes());
            overlay(out, address, &map.known_improvements[civ - 1]);
        }
    }
    // A hundred advances; the places of the wonders follow at once (`0x607736`).
    overlay(out, 0x6076d2, &knowledge[..100]);
}

pub(super) fn export_rules(out: &mut impl Write, rules: &Rules) {
    let mut types = Image::new(40 * rules.unit_names().len());
    for slot in 0..rules.unit_names().len() {
        let base = 40 * slot;
        types.set(
            base + 4,
            rules.unit_flags(slot).unwrap_or_default().to_le_bytes(),
        );
        types.set(
            base + 9,
            [
                rules.unit_domain(slot).unwrap_or_default(),
                (crate::movement::road_steps(rules) * rules.unit_move(slot).unwrap_or_default())
                    as u8,
                rules.unit_range(slot).unwrap_or_default() as u8,
                rules.unit_attack(slot).unwrap_or_default() as u8,
                rules.unit_defense(slot).unwrap_or_default() as u8,
                (10 * rules.unit_hits(slot).unwrap_or_default()) as u8,
                rules.unit_firepower(slot).unwrap_or_default() as u8,
                rules.unit_cost(slot).unwrap_or_default() as u8,
                rules.unit_hold(slot).unwrap_or_default() as u8,
                rules.unit_role(slot).unwrap_or_default(),
            ],
        );
        types.set(base + 0x24, [rules.unit_advanced_flags(slot)]);
    }
    overlay(out, 0x5f4700, &types.0);
    for terrain in 0..16 {
        overlay(
            out,
            0x5d11f0 + 24 * terrain as u32,
            &[
                rules.terrain_move_cost(terrain).unwrap_or_default() as u8,
                rules.terrain_defense(terrain).unwrap_or_default() as u8,
                rules.terrain_yield(terrain, 0).unwrap_or_default() as u8,
                rules.terrain_yield(terrain, 1).unwrap_or_default() as u8,
                rules.terrain_yield(terrain, 2).unwrap_or_default() as u8,
            ],
        );
    }
    for (terrain, &landing) in Bytes::of(rules).landing.iter().enumerate() {
        overlay(out, 0x66f8c6 + 24 * terrain as u32, &[landing as u8]);
    }
    writeln!(out, "rules").unwrap();
}

pub(super) fn engine_row(w: &WorldState, rules: &Rules, bytes: &Bytes, slot: usize) -> String {
    let mut world = w.clone();
    let owner = world.units[slot].owner;
    DRAWS.with_borrow_mut(|d| *d = Some(Vec::new()));
    let answer = world.run_native_ai(rules, None, owner, slot, bytes);
    let draws = DRAWS.with_borrow_mut(|d| d.take().unwrap());
    let ai = world.native_ai.as_ref().unwrap();
    assert_eq!(
        (ai.tally.missing, ai.tally.off_the_map),
        (0, 0),
        "{:?}",
        ai.tally
    );
    let u = &world.units[slot];
    let mem = memory(&world, ai, slot);
    let (x, y) = dest(&world, slot);
    let record = csv([
        i32::from(u.x),
        i32::from(u.y),
        i32::from(flags(&world, ai, slot)),
        i32::from(world.movement_spent(rules, slot).1),
        i32::from(u.damage),
        i32::from(mem.step),
        i32::from(mem.mission),
        i32::from(u.work),
        i32::from(u.orders),
        i32::from(x),
        i32::from(y),
    ]);
    let trace = draws.into_iter().map(csv).collect::<Vec<_>>().join(";");
    let effects = effects(w, &world, owner as usize, slot);
    let trace = if trace.is_empty() { "-" } else { &trace };
    let effects = if effects.is_empty() { "-" } else { &effects };
    format!(
        "{answer} {record} {:08x} {trace} | {effects}",
        ai.rng.state()
    )
}

pub(super) fn assert_envoy_return(
    world: &WorldState,
    rules: &Rules,
    bytes: &Bytes,
    unit: usize,
    name: &str,
    expected: &str,
) {
    if expected.contains("remove-unit:") {
        // The native probe only records removal. The engine consumes the live unit.
        let mut world = world.clone();
        let owner = world.units[unit].owner;
        assert_eq!(
            world.run_native_ai(rules, None, owner, unit, bytes),
            1,
            "{name}"
        );
        assert_eq!(world.units[unit].id, 0, "{name}");
        assert_eq!(
            world.native_ai.as_ref().unwrap().tally.envoy_disbands,
            1,
            "{name}"
        );
        return;
    }
    let actual = engine_row(world, rules, bytes, unit);
    let fields: Vec<_> = expected.split(" | ").collect();
    let (_, record) = fields[0].split_once(' ').expect("native case and record");
    assert_eq!(actual, format!("{record} | {}", fields[2]), "{name}");
}

fn effects(before: &WorldState, after: &WorldState, civ: usize, slot: usize) -> String {
    let mut changes = Vec::new();
    let mut compare = |field: &str, old: &[u8], new: &[u8]| {
        assert_eq!(old.len(), new.len(), "{field} length");
        for (i, (&old, &new)) in old.iter().zip(new).enumerate() {
            if old != new {
                changes.push(format!("{field}:{i}:{old}>{new}"));
            }
        }
    };
    assert_eq!(before.units.len(), after.units.len());
    for (i, (old, new)) in before.units.iter().zip(&after.units).enumerate() {
        if i != slot && old.orders != new.orders {
            compare(&format!("order-{i}"), &[old.orders], &[new.orders]);
        }
    }
    let old_ai = before.native_ai.as_ref().unwrap();
    let new_ai = after.native_ai.as_ref().unwrap();
    compare(
        "plans",
        &note_bytes(&old_ai.plans[civ].notes),
        &note_bytes(&new_ai.plans[civ].notes),
    );
    compare(
        "notes",
        &note_bytes(&old_ai.tables[civ].notes),
        &note_bytes(&new_ai.tables[civ].notes),
    );
    compare(
        "marks",
        &before.ai_state.landmass_flags[civ],
        &after.ai_state.landmass_flags[civ],
    );
    compare(
        "treaty",
        &before.diplomacy[civ].map(u32::to_le_bytes).concat(),
        &after.diplomacy[civ].map(u32::to_le_bytes).concat(),
    );
    compare(
        "attitude",
        &before.ai_state.attitudes[civ],
        &after.ai_state.attitudes[civ],
    );
    changes.join(";")
}

#[test]
#[ignore = "native oracle input export, invoked by tools/ai_land_whole_check.py"]
fn export_land_whole_campaign_worlds() {
    let rules = rules();
    let path = env::var_os("TOTENGINE_E2_EXPORT").expect("path to the scratch overlay file");
    let mut out = BufWriter::new(File::create(path).unwrap());
    export_rules(&mut out, &rules);
    for seed in 1..=SEEDS {
        for (world, slots) in campaign_worlds(seed, &rules) {
            if slots.is_empty() {
                continue;
            }
            writeln!(out, "world {}", world.units.len()).unwrap();
            export_world(&mut out, &world, &rules);
            export_slots(&mut out, &world, seed, slots);
        }
    }
    out.flush().unwrap();
}

pub(super) fn export_slots(out: &mut impl Write, world: &WorldState, seed: u32, slots: Vec<usize>) {
    for slot in slots {
        writeln!(
            out,
            "unit {} {} {slot}",
            key(seed, world, slot),
            world.units[slot].owner
        )
        .unwrap();
    }
}

#[test]
fn land_whole_campaign_replay() {
    let rules = rules();
    let bytes = Bytes::of(&rules);
    let mut vectors = VECTORS.lines().filter(|line| !line.starts_with('#'));
    let mut count = 0;
    for seed in 1..=SEEDS {
        for (world, slots) in campaign_worlds(seed, &rules) {
            for slot in slots {
                let key = key(seed, &world, slot);
                let actual = format!("{key} {}", engine_row(&world, &rules, &bytes, slot));
                let expected = vectors
                    .next()
                    .expect("native vector for each selected slot");
                let (record, rest) = expected.split_once(" | ").expect("native record");
                let (_calls, effects) = rest.split_once(" | ").expect("native side effects");
                assert_eq!(format!("{record} | {effects}"), actual, "{key}");
                count += 1;
            }
        }
    }
    assert_eq!(vectors.next(), None, "unreplayed native vectors");
    assert_eq!(count, (SEEDS as usize) * PER_SEED);
}
