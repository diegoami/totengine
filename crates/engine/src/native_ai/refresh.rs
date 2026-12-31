//! Project the live surface neighbourhood into the original unit refresh's note and meeting calls.

use crate::refresh::{refresh_seen, RCity, RUnit, RefreshInputs, Seen, TypeRow, SIGHT};
use crate::WorldState;
use std::collections::BTreeMap;
use tot_kit::Rules;

impl WorldState {
    pub(crate) fn refresh_native_unit_notes(&mut self, rules: &Rules, slot: usize, active: u8) {
        if self.native_ai.as_ref().is_none_or(|ai| ai.civs == 0) {
            return;
        }
        let Some(unit) = self
            .units
            .get(slot)
            .filter(|unit| unit.id != 0 && unit.owner < 8)
        else {
            return;
        };
        if self.map.stored_index(unit.x, unit.y).is_none() {
            return;
        }
        let (input, slots) = self.native_refresh_inputs(rules, slot);
        let mut movement = None;
        let noticed = refresh_seen(&input, &mut |seen| match seen {
            Seen::Meeting { civ, other } => {
                self.meet_natively(rules, civ, other);
                Some(self.diplomacy)
            }
            Seen::Note(note) => {
                let civ = u8::try_from(note.civ).ok()?;
                let movement: &[i32] = if civ == active && matches!(note.kind, 2 | 3) {
                    movement.get_or_insert_with(|| {
                        let left = self.units.iter().map(|unit| unit.moves_left as i32);
                        left.collect::<Vec<_>>()
                    })
                } else {
                    &[]
                };
                self.with_native_ai_notes(civ, |world, table| {
                    world.ai_note(
                        rules,
                        table,
                        note.civ,
                        note.at,
                        note.kind,
                        note.value,
                        0,
                        i32::from(active),
                        movement,
                    );
                });
                None
            }
        });
        for (unit, civs) in slots.into_iter().zip(noticed) {
            self.set_noticed(unit, civs);
        }
    }

    /// With the slot of each unit in it.
    fn native_refresh_inputs(&self, rules: &Rules, slot: usize) -> (RefreshInputs, Vec<usize>) {
        let (x, y) = (self.units[slot].x, self.units[slot].y);
        let local = |tx: u16, ty: u16| {
            self.x_distance(i32::from(x), i32::from(tx)) <= 4 && y.abs_diff(ty) <= 4
        };
        let mut stacks = BTreeMap::<_, Vec<_>>::new();
        let (mut units, mut slots) = (Vec::new(), Vec::new());
        let mut mover = 0;
        let mut type_count = 0;
        for (index, unit) in self.units.iter().enumerate() {
            if unit.id == 0 || !local(unit.x, unit.y) {
                continue;
            }
            let entry = units.len();
            if index == slot {
                mover = entry;
            }
            let type_id = usize::from(unit.type_id);
            type_count = type_count.max(type_id + 1);
            slots.push(index);
            units.push(RUnit {
                x: i32::from(unit.x),
                y: i32::from(unit.y),
                type_id,
                owner: unit.owner as i8,
                vis: self.noticed_by(rules, index),
                order: unit.orders,
                prev: -1,
                next: -1,
                live: true,
            });
            stacks
                .entry((unit.x, unit.y, unit.owner))
                .or_default()
                .push((unit.stack_pos, entry));
        }
        for group in stacks.values_mut() {
            group.sort_unstable();
            for pair in group.windows(2) {
                let (head, next) = (pair[0].1, pair[1].1);
                units[head].next = next as i16;
                units[next].prev = head as i16;
            }
        }
        let mut tiles = vec![[0; 6]; self.map.terrain.len()];
        for (dx, dy) in SIGHT {
            let Some((tx, ty)) = self.offset_tile(x, y, dx, dy) else {
                continue;
            };
            let i = self.map.stored_index(tx, ty).unwrap();
            // Live units supply occupancy. Ordinary engine actions do not maintain the saved unit bit.
            let occupied = stacks.keys().any(|&(ux, uy, _)| (ux, uy) == (tx, ty));
            tiles[i] = [
                self.map.terrain[i],
                self.map.improvements[i] & !1 | u8::from(occupied),
                self.map.site_bits[i] << 5,
                self.map.landmass[i],
                self.map.visible[i],
                self.map.owner[i] << 4,
            ];
        }
        let cities = self
            .cities
            .iter()
            .filter(|city| city.city_id != 0 && city.map_id == 0 && local(city.x, city.y))
            .map(|city| RCity {
                x: i32::from(city.x),
                y: i32::from(city.y),
                owner: (city.owner & 0x0f) as i8,
                size: city.size as i8,
                known: city.known_to,
                remembered: city.known_sizes.map(|size| size as i8),
                live: true,
            })
            .collect();
        let inputs = RefreshInputs {
            slot: mover,
            notify: true,
            net: 0,
            human: self.human_mask,
            active: -1,
            byte57: 0,
            word640: 0,
            word5e50: 0,
            turn: self.turn,
            width: self.logical_width(),
            height: self.map.stored_h as i32,
            flat: !self.wraps(),
            types: (0..type_count)
                .map(|id| TypeRow {
                    flags: rules.unit_flags(id).unwrap_or(0),
                    domain: rules.unit_domain(id).unwrap_or(0) as i8,
                    attack: rules.unit_attack(id).unwrap_or(0) as i8,
                    role: rules.unit_role(id).unwrap_or(0) as i8,
                })
                .collect(),
            treaty: self.diplomacy,
            tiles,
            caches: Vec::new(),
            units,
            cities,
        };
        (inputs, slots)
    }
}
