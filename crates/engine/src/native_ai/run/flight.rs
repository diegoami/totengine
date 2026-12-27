//! The aircraft and missile branches after the unit AI's prologue.

use super::{Entry, Exit, Thought};
use crate::ai_ferry::air::{AirFullType, AirRoutineInputs};
use crate::ai_missile::MissileInputs;
use crate::WorldState;
use tot_kit::Rules;

#[derive(Default)]
pub(super) struct Effects {
    pub aircraft: bool,
    pub missile: bool,
    pub launched: bool,
    pub stamp: Option<(usize, i16)>,
}

#[derive(Debug, PartialEq, Eq)]
enum FlightTail {
    Walk,
    Finish,
    Direction(i32),
    Missile,
    Rest,
}

/// `0x50fdce..0x50fe86`: an aircraft can leave via three tails, or fall
/// through to the missile attack-byte test with every other unit.
fn flight_tail(air: Option<i32>, attack: i8) -> FlightTail {
    match air {
        Some(-2) => FlightTail::Walk,
        Some(-1) => FlightTail::Finish,
        Some(direction @ 0..) => FlightTail::Direction(direction),
        _ if attack >= 0x63 => FlightTail::Missile,
        _ => FlightTail::Rest,
    }
}

impl Thought<'_> {
    pub(super) fn flight_dispatch(
        &mut self,
        w: &mut WorldState,
        rules: &Rules,
        typ: usize,
    ) -> Option<Exit> {
        let air = if self.f(0x144) == 1 {
            let answer = self.aircraft(w, rules, typ);
            self.set(0xc8, answer);
            Some(answer)
        } else {
            None
        };
        let attack = rules.unit_attack(typ).unwrap_or(0) as i8;
        match flight_tail(air, attack) {
            FlightTail::Walk => Some(Exit::Composed(Entry::Walk)),
            FlightTail::Finish => Some(Exit::Composed(Entry::Finish)),
            FlightTail::Direction(direction) => {
                self.set(0xc4, direction);
                Some(Exit::Composed(Entry::Apply))
            }
            FlightTail::Missile => {
                self.launch_missile(w, rules, typ);
                Some(Exit::Composed(Entry::Apply))
            }
            FlightTail::Rest => None,
        }
    }

    fn aircraft(&mut self, w: &mut WorldState, rules: &Rules, typ: usize) -> i32 {
        let unit = self.unit;
        let role = self.f(0xe0);
        let owner = w.units[unit].owner;
        let types = (0..rules.unit_names().len())
            .map(|t| AirFullType {
                flags: rules.unit_flags(t).unwrap_or(0),
                domain: rules.unit_domain(t).unwrap_or(0) as i8,
                fuel: rules.unit_range(t).unwrap_or(0) as i8,
                attack: rules.unit_attack(t).unwrap_or(0) as i8,
                defense: rules.unit_defense(t).unwrap_or(0) as i8,
                hp: rules.unit_hits(t).unwrap_or(1).wrapping_mul(10) as i8,
                fp: rules.unit_firepower(t).unwrap_or(1) as i8,
                cost: rules.unit_cost(t).unwrap_or(0) as i8,
                hold: rules.unit_hold(t).unwrap_or(0) as i8,
            })
            .collect();
        let unit_bytes = if role == 3 {
            w.units
                .iter()
                .enumerate()
                .map(|(slot, u)| {
                    if u.id == 0 {
                        return (0, 0);
                    }
                    // The aircraft's own word too: a veteran's strength counts half more (`0x50e054`).
                    let flags = self
                        .unit_memories
                        .get(slot)
                        .filter(|m| m.id == u.id)
                        .map_or(0, |m| m.flags);
                    let record = flags
                        | if u.veteran { 0x2000 } else { 0 }
                        | if u.automated { 0x8000 } else { 0 };
                    // The bombing pass tests only this aircraft's owner's visibility bit.
                    let seen = u8::from(w.sees_now(owner, u.x, u.y)) << owner;
                    (record, seen)
                })
                .collect()
        } else {
            Vec::new()
        };
        let result = w.air_routine(
            rules,
            unit,
            &AirRoutineInputs {
                type_arg: typ,
                role,
                own_dist: self.f(0x38),
                landmass: self.f(0xfc),
                f158: self.f(0x158),
                at: (self.f(0xd0), self.f(0xe4)),
                mission_in: self.frame.get(0xa0).unwrap_or(0),
                unit_fuel: i32::from(w.units[unit].work as i8),
                allowance: i32::from(w.movement_spent(rules, unit).0),
                moves_left: w.units[unit].moves_left as i32,
                move_unit: w.movement_parts(rules) as i32,
                types,
                terrain_def: self.bytes.terrain[1].to_vec(),
                unit_bytes,
                words: [
                    i32::from(w.research_settings.flags),
                    i32::from(w.ai_state.scenario_flags.unwrap_or(0)),
                    i32::from(w.turn),
                    // The civ the scenario is about; 0 for none, whose units do not come here.
                    (w.scenario_objectives).map_or(0, |o| i32::from(o.protagonist_word)),
                ],
            },
        );
        self.flight.aircraft = true;
        self.set(0xd0, result.at.0);
        self.set(0xe4, result.at.1);
        self.set(0xa0, result.mission_ptr);
        if result.cleared_b {
            self.rec.b0b = 0;
        }
        for call in &result.calls {
            let fields: Vec<&str> = call.split(':').collect();
            match fields.as_slice() {
                ["home", _] => {
                    w.go_home(rules, unit);
                    self.read_back(w, rules);
                }
                ["goto", _, mission, x, y] => {
                    self.go_to(
                        w,
                        mission.parse().unwrap(),
                        (x.parse().unwrap(), y.parse().unwrap()),
                    );
                }
                ["move", _, x, y, "0", "1"] => {
                    w.place_at_head(&[unit], (x.parse().unwrap(), y.parse().unwrap()));
                }
                _ => unreachable!("unknown original aircraft call {call}"),
            }
        }
        if let Some(mission) = result.mission_byte {
            self.rec.mission = mission as u8;
        }
        result.answer
    }

    fn launch_missile(&mut self, w: &mut WorldState, rules: &Rules, typ: usize) {
        let unit = self.unit;
        let tables = self.civ_tables();
        let result = w.missile_launch(
            unit,
            &MissileInputs {
                allowance: i32::from(w.movement_spent(rules, unit).0),
                move_unit: w.movement_parts(rules) as u8,
                unit_words: tables.map(|t| t.attack_defence as i16),
                city_words: w.city_counts,
                byte_69ad: tables.map(|t| t.types[0x2d]),
                type_count: self.tables.types.get(typ).copied().unwrap_or(0),
                city_count: w.cities.len(),
                stamps: std::array::from_fn(|civ| self.foreign_plans[civ].stamps[self.me]),
            },
        );
        self.flight.missile = true;
        if let Some((x, y)) = result.launch {
            w.place_at_head(&[unit], (x as u16, y as u16));
            self.rec.b0b = 0;
            self.flight.launched = true;
        }
        self.flight.stamp = result.stamp;
        self.set(0xd0, i32::from(w.units[unit].x));
        self.set(0xe4, i32::from(w.units[unit].y));
        self.set(0xc4, result.answer);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai_ferry::ring::tests::frame_of;

    #[test]
    fn native_flight_dispatch_vectors() {
        let cases = include_str!("../../../../../docs/evidence/ai-flight-dispatch-vectors.txt");
        let mut count = 0;
        for line in cases.lines().skip(1) {
            let fields: Vec<_> = line.split_whitespace().collect();
            let attack = fields[1].parse().unwrap();
            let air = (fields[0] == "1").then(|| fields[2].parse().unwrap());
            let tail = match fields[8] {
                "51b26f" => FlightTail::Walk,
                "51b26a" => FlightTail::Finish,
                "51b265" => FlightTail::Direction(frame_of(fields[10])[&0xc4] as i32),
                "51b260" => FlightTail::Missile,
                "50fe86" => FlightTail::Rest,
                stop => panic!("unexpected native exit {stop}"),
            };
            assert_eq!(flight_tail(air, attack), tail, "{line}");
            let calls = fields[9];
            assert_eq!(calls.contains("air:"), air.is_some());
            assert_eq!(calls.contains("missile:"), tail == FlightTail::Missile);
            count += 1;
        }
        assert_eq!(count, 2000);
    }
}
