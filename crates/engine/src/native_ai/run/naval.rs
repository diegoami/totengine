//! The original's sea-domain decisions between the healing and pillage blocks.

use super::{plan_clear, CivTables, Entry, Exit, Thought};
use crate::ai_ferry::pickers::{ExploreInputs, ForeignPickInputs, OwnPickInputs, TradePickInputs};
use crate::ai_ferry::ring::{RingSearchInputs, RingTables};
use crate::ai_ferry::{
    FerryCityPickInputs, FerryEntryInputs, FerryWarCityInputs, Role4ContInputs, Role4Inputs,
    SeaStackInputs,
};
use crate::ferry_search::{FerryInputs, FerryTables};
use crate::movement::{NEIGHBOURS, OCEAN_TERRAIN};
use crate::WorldState;
use tot_kit::Rules;

impl Thought<'_> {
    /// `0x5125a8..0x515af3`. The caller continues into pillage when a ship has not left for a tail.
    pub(super) fn naval(&mut self, w: &mut WorldState, rules: &Rules) -> Option<Exit> {
        let unit = self.unit;
        let role = self.f(0xe0);
        let stack = w.sea_stack_pass(
            rules,
            unit,
            &SeaStackInputs {
                domain: 2,
                role,
                own_slot: self.f(0x3c),
                requested: self.frame.get(0x11c).unwrap_or(0),
                own_distance: self.f(0x38),
                counter: self.f(0xf4),
            },
        );
        self.take(&stack.frame);
        if !stack.plan_calls.is_empty() {
            let u = &w.units[unit];
            let at = (i32::from(u.x), i32::from(u.y));
            for kind in [2, 0x12] {
                plan_clear(w, &mut self.plans.notes, kind, at, 0);
            }
        }
        if stack.stop == "5127d5" {
            if let Some(exit) = self.transport(w, rules) {
                return Some(exit);
            }
        }
        self.naval_destination(w, rules, role)
    }

    /// `0x5127d5..0x514344`: load in port, or look for a place to land.
    fn transport(&mut self, w: &mut WorldState, rules: &Rules) -> Option<Exit> {
        let unit = self.unit;
        let nearest_dist = self.f(0x178);
        let own_dist = self.f(0x38);
        let own = self.f(0x3c);
        let mask = self.f(8) as u32;
        let cleared = self.f(0x30);
        let counter = self.f(0xf4);
        let hold_flag = self.f(0x1c);
        let lm = self.f(0xfc);
        let prelude = w.role4_prelude(
            rules,
            unit,
            &Role4Inputs {
                nearest_dist,
                mask,
                cleared,
                hold_flag,
            },
        );
        self.take(&prelude.frame);
        if prelude.stop == "512950" {
            let tables = self.ferry_tables(w);
            let search = w.ferry_port_search(
                rules,
                unit,
                &FerryInputs {
                    own,
                    own_distance: own_dist,
                    unit_landmass: lm,
                    byte_f: w.units[unit].work as i8,
                },
                &tables,
            );
            self.take(&search.frame);
            if search.byte_e != 0 {
                self.rec.mission = search.byte_e;
                self.read_back(w, rules);
            }
            // Without a candidate, the score prevents a read of its city slot on the native path.
            let continuation = w.role4_continuation(
                rules,
                unit,
                &Role4ContInputs {
                    nearest_dist,
                    mask,
                    cleared,
                    best: self.f(0x34),
                    counter28: self.frame.get(0x28).unwrap_or(0),
                    selected: self.frame.get(0x160).unwrap_or(-1),
                    flag140: self.f(0x140),
                    own_distance: own_dist,
                    unit_landmass: lm,
                    counter,
                    own_slot: own,
                    d8: self.frame.get(0xd8).unwrap_or(0),
                    dest_x: i32::from(self.rec.goto.0),
                    dest_y: i32::from(self.rec.goto.1),
                },
                &tables,
                &mut |lo, hi| self.ship_draw(lo, hi),
            );
            self.take(&continuation.frame);
            for note in continuation.notes {
                let parts: Vec<i32> = note.split(':').map(|s| s.parse().unwrap()).collect();
                if let [civ, x, y, kind, value, 0] = parts.as_slice() {
                    self.ship_note(w, rules, *civ, (*x, *y), *kind, *value);
                }
            }
            if continuation.stop == "51b1d4" {
                return Some(Exit::Composed(Entry::Apply));
            }
        }
        let entry = w.ferry_entry(
            rules,
            unit,
            &FerryEntryInputs {
                own_distance: own_dist,
                flag_c0: self.f(0xc0),
                flag90: self.f(0x90),
                hold_flag,
                nearest_dist,
                unit_landmass: lm,
                mission: i32::from(self.rec.mission),
            },
        );
        self.take(&entry.frame);
        if entry.stop != "5135f7" {
            return None;
        }
        let found = w.ring_search(
            rules,
            unit,
            &RingSearchInputs {
                mask,
                nearest: self.f(0x84),
                nearest_dist,
                nearest_lm: self.f(0x100),
                own_slot: own,
                own_dist,
                a4: self.f(0xa4),
                health: self.f(0xd4),
                f4: counter,
                f16c: self.frame.get(0x16c).unwrap_or(0),
                mission: i32::from(self.rec.mission),
                move_byte: w.movement_parts(rules) as i32,
                moves: w.units[unit].moves_left as i32,
                hostile_none: hostile_before_treaties(w, self.me),
                landing: self.bytes.landing,
                tables: self.ring_tables(w),
            },
        );
        w.ai_state.landmass_flags[self.me].copy_from_slice(&found.marks);
        self.rec.mission = found.mission_write.unwrap_or(self.rec.mission);
        // Landing spends the mover after the note. An ensuing order sent by the note cannot
        // replace the mover's clear order in that case.
        for (civ, x, y, value) in found.notes {
            self.ship_note(w, rules, civ, (x, y), 2, value);
        }
        if found.spends != 0 {
            w.units[unit].orders = crate::unit_orders::NONE;
            w.units[unit].moves_left = 0;
        }
        self.read_back(w, rules);
        match found.stop {
            "51b1cf" => {
                if let Some(direction) = found.direction {
                    self.set(0xc4, direction);
                }
                Some(Exit::Composed(Entry::Apply))
            }
            "51b1ca" | "51b1c5" => Some(Exit::Composed(Entry::Finish)),
            _ => None,
        }
    }

    /// `0x514344..0x515af3`: choose a city or coast, in the original's priority order.
    fn naval_destination(&mut self, w: &mut WorldState, rules: &Rules, role: i32) -> Option<Exit> {
        let unit = self.unit;
        let mask = self.f(8) as u32;
        let own_dist = self.f(0x38);
        let own_slot = self.f(0x3c);
        let body = self.f(0xfc);
        let city_count = w.cities.len() as i32;
        let city = w.ferry_city_pick(
            rules,
            unit,
            &FerryCityPickInputs {
                hold_flag: self.f(0x1c),
                role,
                busy: self.f(0x158),
                mask,
                own_distance: own_dist,
                own_slot,
                unit_landmass: body,
                city_count,
                counters: self.civ_tables().map(|t| t.policy.to_vec()).to_vec(),
                ai_slots: self.tables.notes.to_vec(),
            },
        );
        self.take(&city.frame);
        self.rec.mission = city.mission_write.unwrap_or(self.rec.mission);
        match city.stop {
            "51b1c0" => return Some(Exit::Return(self.f(0xe8))),
            "515af3" => return None,
            _ => {}
        }
        let war = w.ferry_war_city_pick(
            unit,
            &FerryWarCityInputs {
                mask,
                own_distance: own_dist,
                own_slot,
                unit_landmass: body,
                city_count,
            },
        );
        self.take(&war.frame);
        self.rec.mission = war.mission_write.unwrap_or(self.rec.mission);
        let water = region_water_sets(w);
        let foreign = w.ferry_foreign_pick(
            unit,
            &ForeignPickInputs {
                mask,
                own_dist,
                own_slot,
                body,
                city_count,
                active: i32::from(w.power_order[7]),
                water: water.clone(),
            },
        );
        self.take(&foreign.frame);
        self.rec.mission = foreign.mission_write.unwrap_or(self.rec.mission);
        let trade = w.ferry_trade_pick(
            rules,
            unit,
            &TradePickInputs {
                mask,
                own_dist,
                own_slot,
                body,
                city_count,
                water: water.clone(),
                stale: self.frame.get(0x74).unwrap_or(-1),
                counts: w.city_counts.map(i32::from),
            },
        );
        self.take(&trade.frame);
        self.rec.mission = trade.mission_write.unwrap_or(self.rec.mission);
        let own = w.ferry_own_pick(
            unit,
            &OwnPickInputs {
                mask,
                own_dist,
                own_slot,
                body,
                city_count,
                counters: self.tables.policy.to_vec(),
            },
        );
        self.take(&own.frame);
        self.rec.mission = own.mission_write.unwrap_or(self.rec.mission);
        let explore = w.ferry_explore(
            rules,
            unit,
            &ExploreInputs {
                own_dist,
                own_slot,
                body,
                water,
                mission: i32::from(self.rec.mission),
                lm_cities: crate::restart::fertile_landmass_tiles(w)
                    .map(i32::from)
                    .to_vec(),
                cities_by_lm: w.ai_state.city_landmasses[self.me].to_vec(),
            },
            &mut |lo, hi| self.ship_draw(lo, hi),
        );
        self.take(&explore.frame);
        self.rec.mission = explore.mission_write.unwrap_or(self.rec.mission);
        self.read_back(w, rules);
        None
    }

    fn ship_draw(&mut self, lo: i32, hi: i32) -> i32 {
        use crate::ai_ferry::strike::StrikeCallees;
        self.ask.rand(lo, hi)
    }

    pub(super) fn civ_tables(&self) -> [&CivTables; 8] {
        std::array::from_fn(|civ| {
            if civ == self.me {
                &self.tables
            } else {
                &self.foreign_tables[civ]
            }
        })
    }

    fn ferry_tables(&self, w: &WorldState) -> FerryTables {
        let tables = self.civ_tables();
        FerryTables {
            want: tables.iter().map(|t| t.military.to_vec()).collect(),
            fear: tables.iter().map(|t| t.strength.to_vec()).collect(),
            allow: tables.iter().map(|t| t.caravans.to_vec()).collect(),
            boost: w
                .ai_state
                .landmass_flags
                .iter()
                .map(|row| row.to_vec())
                .collect(),
            counter: tables.iter().map(|t| t.policy.to_vec()).collect(),
            cities: w
                .ai_state
                .city_landmasses
                .iter()
                .map(|row| row.to_vec())
                .collect(),
        }
    }

    fn ring_tables(&self, w: &WorldState) -> Vec<RingTables> {
        let fertile = crate::restart::fertile_landmass_tiles(w);
        let mut size = [0i32; 256];
        if w.map.landmass_sizes.is_empty() {
            for (&terrain, &lm) in w.map.terrain.iter().zip(&w.map.landmass) {
                size[usize::from(lm)] += i32::from(terrain != OCEAN_TERRAIN);
            }
        } else {
            for (dst, &source) in size.iter_mut().zip(&w.map.landmass_sizes) {
                *dst = i32::from(source);
            }
        }
        (0..256)
            .map(|lm| RingTables {
                words: u32::from(self.tables.military[lm]),
                cities: w.ai_state.city_landmasses[self.me][lm],
                counter: self.tables.policy[lm],
                mark: w.ai_state.landmass_flags[self.me][lm],
                lm_size: size[lm],
                lm_cities: i32::from(fertile[lm]),
            })
            .collect()
    }

    fn ship_note(
        &mut self,
        w: &mut WorldState,
        rules: &Rules,
        civ: i32,
        at: (i32, i32),
        kind: i32,
        value: i32,
    ) {
        let left: Vec<_> = w.units.iter().map(|unit| unit.moves_left as i32).collect();
        for (slot, _, _) in w.ai_note(
            rules,
            &mut self.tables.notes,
            civ,
            at,
            kind,
            value,
            0,
            civ,
            &left,
        ) {
            w.units[slot].carrier = None;
        }
    }
}

/// The byte before the attitude row and the word before the treaty row, read by `0x45485b(me, -1)`.
fn hostile_before_treaties(w: &WorldState, civ: usize) -> bool {
    let word = w.ai_state.civ_word_1c[civ] as u16;
    word & 0x2000 != 0 || (word & 8 == 0 && word & 5 == 1 && w.diplomacy[civ][7] >> 24 >= 50)
}

/// The water-body bitsets of the map's land regions. They are made anew when the ground or its regions have changed; every ship
/// asks for them, so the ones made last are kept, for the thread, with what they were made of.
fn region_water_sets(w: &WorldState) -> Vec<Vec<u8>> {
    thread_local! {
        static LAST: std::cell::RefCell<Option<WaterSets>> = const { std::cell::RefCell::new(None) };
    }
    let round = (w.map.stored_w, w.wraps(), w.column(-1));
    LAST.with_borrow_mut(|last| {
        let same = |l: &&WaterSets| {
            l.round == round && l.terrain == w.map.terrain && l.landmass == w.map.landmass
        };
        if let Some(last) = last.as_ref().filter(same) {
            return last.water.clone();
        }
        let water = water_sets_of(w);
        *last = Some(WaterSets {
            round,
            terrain: w.map.terrain.clone(),
            landmass: w.map.landmass.clone(),
            water: water.clone(),
        });
        water
    })
}

struct WaterSets {
    /// How the map goes round, which says who is whose neighbour.
    round: (usize, bool, i32),
    terrain: Vec<u8>,
    landmass: Vec<u8>,
    water: Vec<Vec<u8>>,
}

fn water_sets_of(w: &WorldState) -> Vec<Vec<u8>> {
    let mut water = vec![vec![0; 32]; 256];
    for (tile, &terrain) in w.map.terrain.iter().enumerate() {
        if terrain == OCEAN_TERRAIN {
            continue;
        }
        let (x, y) = w.map.place(tile);
        let region = usize::from(w.map.landmass[tile]);
        for (dx, dy) in NEIGHBOURS {
            let Some((nx, ny)) = w.offset_tile(x, y, dx, dy) else {
                continue;
            };
            let i = w.map.stored_index(nx, ny).expect("an adjacent map tile");
            if w.map.terrain[i] == OCEAN_TERRAIN {
                let body = usize::from(w.map.landmass[i]);
                water[region][body / 8] |= 1 << (body % 8);
            }
        }
    }
    water
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::newgame::{self, NewGameConfig};

    /// The sets that are kept are those of the world that is asked about, whatever was asked before.
    #[test]
    fn the_kept_water_is_that_of_this_ground() {
        let rules = include_str!("../../../tests/fixtures/campaign-rules.txt");
        let rules = tot_kit::parse_rules(rules);
        let world = |seed: u32, width: u16| {
            let mut config = NewGameConfig::default();
            (config.world.seed, config.world.width) = (seed, width);
            newgame::generate(config, &rules).unwrap()
        };
        let agrees = |w: &WorldState| {
            for _ in 0..2 {
                assert!(region_water_sets(w) == water_sets_of(w));
            }
        };
        let (mut one, other) = (world(1, 80), world(2, 100));
        for w in [&one, &other, &one] {
            agrees(w);
        }
        assert!(region_water_sets(&one) != region_water_sets(&other));
        // The sea takes every third square of land, which keeps its number; then the regions alone are numbered anew.
        let water = region_water_sets(&one);
        let land = (0..one.map.terrain.len()).filter(|&t| one.map.terrain[t] != OCEAN_TERRAIN);
        for tile in land.step_by(3).collect::<Vec<_>>() {
            one.map.terrain[tile] = OCEAN_TERRAIN;
        }
        agrees(&one);
        let flooded = region_water_sets(&one);
        assert!(flooded != water);
        for region in &mut one.map.landmass {
            *region = region.wrapping_add(9);
        }
        agrees(&one);
        assert!(region_water_sets(&one) != flooded);
    }
}
