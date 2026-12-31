//! A unit crosses to another map, for a person's command (`0x549ce7`): the ported kernels asked with the engine's world.
//!
//! * **Where** (static, `0x549dbe..0x549ec1`): outside a city a transporter on the tile comes first
//!   ([`crate::map_transporter`]), to its far end; else the unit's own ability ([`crate::map_transit`]), where a
//!   person picks when more than one map is reachable ([`crate::map_choice`]). A crossing keeps x and y.
//! * **Whether** the unit is let in there, [`crate::map_crossing::cross`] says, native.
//! * **What then happens** is done with the engine's own moves, which take a ship's cargo along and renumber the
//!   stacks: no movement is spent, a unit without an attack goes to the bottom, sleepers wake, a village is entered.
//!   `the_crossing_does_what_the_kernel_does` compares the two.
//!
//! **Policy.** A unit without movement left does not cross: in the original it is no longer the one a person commands. A
//! refusal changes nothing; the original takes the unit's Go To from it. After 48 crossings on an automatic order the
//! original asks whether to go on; the engine has no such orders across maps.
//!
//! **The original's AI** asks [`crate::ai_map_way`] and goes the same way ([`WorldState::computer_way`]).
//!
//! **Not here:** a unit in a city ([`crate::city_transporter`]).

use crate::ai_map_way::{Step, Times, Way};
use crate::map_building::{put, take_away, Builder, Site};
use crate::map_choice::{choose_map, Chooser};
use crate::map_crossing::{cross, Callees, Kind, Passage, Rider, Setting, Show, Spot};
use crate::map_transit::{native_transit, Crossing, Traveller};
use crate::map_transporter::{may_use, transporter_at, Passenger, Transporter};
use crate::several_maps::{map_of, row_on, without_map};
use crate::WorldState;
use tot_kit::Rules;

/// `NOTRANSPORTER`, in our words.
pub(crate) const NO_WAY: &str = "this unit has no way to another map from here";
pub const IN_A_CITY: &str =
    "out of a city a unit goes to another map only by the city's own Transporter, which this one does not have";
pub const NOT_LET_IN: &str = "the unit cannot stand at this place on the other map";
pub(crate) const SPENT: &str = "the unit has no movement left";

/// The records of the save's transporter section (`0x6031e8`, 14 bytes each): x, y, map, x, y, map, tag.
pub(crate) fn transporters(sav: &tot_kit::SaveFile) -> Vec<Transporter> {
    let records = sav.transporters.iter();
    records
        .map(|r| {
            let word = |at: usize| i16::from_le_bytes([r[at], r[at + 1]]);
            Transporter {
                ends: [
                    (word(0), word(2), r[4] as i8),
                    (word(6), word(8), r[10] as i8),
                ],
                tag: r[11] as i8,
            }
        })
        .collect()
}

fn links(rules: &Rules) -> Vec<(i8, i8)> {
    let links = rules.transport_relationships();
    links.iter().map(|&(a, b)| (a as i8, b as i8)).collect()
}

/// What the unit AI knows of its unit besides the world, for the block `0x516a6e`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Asks {
    /// Under a Go To; and the last one's place, with the map word of the record.
    pub going: bool,
    pub goal: ((i16, i16), i16),
    /// The civ's policy for the landmass it stands on is to expand.
    pub expands: bool,
}

/// A map that a unit can build a transporter to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Buildable {
    pub map: usize,
    /// The place there lets one be built now.
    pub open: bool,
    /// Which of the original's three kinds; nothing but the picture and a computer's choice depend on it.
    pub kinds: Vec<u8>,
}

/// What the unit AI knows of its Settlers for the block `0x516d97`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Founds {
    pub distance: i32,
    pub own: bool,
    pub closed: bool,
}

struct Quiet;

impl Callees for Quiet {
    fn refresh(&mut self, _: &mut Passage, _: usize) {}
    fn hut(&mut self, _: &mut Passage, _: usize) {}
    fn stop_asked(&mut self, _: &Passage, _: usize) -> bool {
        false
    }
    fn show(&mut self, _: &Passage, _: Show) {}
}

impl WorldState {
    /// The tile at x and the plain row y on each map, as the original's records have it.
    fn spots(&self, rules: &Rules, x: u16, y: u16) -> Vec<Spot> {
        let spot = |map: usize| {
            let at = (x, row_on(map, y));
            let i = self.map.stored_index(at.0, at.1)?;
            let flag = |on: bool, bit: u8| if on { bit } else { 0 };
            let standing = self.units.iter().any(|u| u.id != 0 && (u.x, u.y) == at);
            Some(Spot {
                tile: [
                    self.map.terrain[i]
                        | flag(self.map.special[i], 0x40)
                        | flag(self.map.river[i], 0x80),
                    self.map.improvements[i] & !1 | flag(standing, 1),
                    0,
                    self.map.landmass[i],
                    self.map.visible[i],
                    self.map.owner[i] << 4,
                ],
                impassable: crate::terrain_work::closed_terrains(rules, map),
                seed: self.map.seed(map),
                huts: self.map.huts_enabled,
            })
        };
        (0..self.map.maps()).filter_map(spot).collect()
    }

    /// The maps the unit can go to from where it stands, in map order, and whether each is open; or why it cannot.
    pub(crate) fn ways_across(
        &self,
        rules: &Rules,
        unit: usize,
    ) -> Result<Vec<(usize, bool)>, &'static str> {
        let u = (self.units.get(unit)).filter(|u| u.id != 0 && u.owner < 8);
        let u = u.ok_or("no such unit")?;
        let (map, y) = (map_of(u.y), without_map(u.y));
        let spots = self.spots(rules, u.x, y);
        if spots.len() < 2 || map >= spots.len() {
            return Err(NO_WAY);
        }
        if self.city_at(u.x, u.y).is_some() {
            return Err(IN_A_CITY);
        }
        if u.moves_left == 0 {
            return Err(SPENT);
        }
        let kind = usize::from(u.type_id);
        let here = &spots[map].tile;
        let crossings: Vec<Crossing> = (spots.iter())
            .map(|s| Crossing {
                tile: s.tile,
                impassable: s.impassable,
            })
            .collect();
        let (links, flags) = (links(rules), rules.unit_advanced_flags(kind));
        // `0x5704fa`: the tile has a transporter, and an owner.
        if here[1] & 0x82 == 0x82 && here[5] >> 4 != 0xF {
            let at = transporter_at(&self.transporters, u.x as i16, y as i16, map as i8);
            let passenger = Passenger {
                use_site: self.links_of(rules, kind, 4) as i16,
                flags,
                owner: u.owner,
            };
            let far = at.and_then(|at| {
                let site = &self.transporters[at];
                let far = usize::try_from(site.far_end(map as i8)).ok()?;
                let there = crossings.get(far)?;
                may_use(&passenger, site, &links, there).then_some(far)
            });
            if let Some(far) = far {
                return Ok(vec![(far, true)]);
            }
        }
        let (traveller, stack) = self.traveller(rules, unit);
        let Traveller { native, domain, .. } = traveller;
        if !native_transit(&traveller, &stack, map, &links, &crossings, true) {
            return Err(NO_WAY);
        }
        let chooser = Chooser {
            native,
            domain,
            owner: u.owner,
            slot: unit,
            map,
            human: true,
            turn: self.turn as u16,
        };
        let tiles: Vec<[u8; 6]> = spots.iter().map(|s| s.tile).collect();
        let mut entries = Vec::new();
        let only = choose_map(&chooser, &links, &tiles, true, &mut |menu| {
            entries = menu.entries.clone();
            None
        });
        if let Some(only) = only {
            entries.push((only, true));
        }
        if entries.iter().any(|&(_, open)| open) {
            Ok(entries)
        } else {
            Err(NO_WAY)
        }
    }

    /// The transporters on tiles the civ knows, and which of `units` can cross now: what a person learns by looking and
    /// by the command.
    pub(crate) fn look_across(
        &self,
        rules: &Rules,
        seen: &crate::player::Observation,
        units: &[usize],
    ) -> crate::player::Across {
        let sites = self.transporters.iter().filter(|t| t.tag != -1);
        let ends = sites.flat_map(|t| t.ends.map(|end| (t, end)));
        let known = |(t, (_, _, map)): (&Transporter, (i16, i16, i8))| {
            // The first end's place counts ([`transporter_at`]).
            let (x, y, _) = t.ends[0];
            let (x, y) = (u16::try_from(x).ok()?, u16::try_from(y).ok()?);
            let at = (x, row_on(usize::try_from(map).ok()?, y));
            let i = self.map.stored_index(at.0, at.1)?;
            let shown = self.map.improvements[i] & 0x82 == 0x82;
            let there = usize::try_from(t.far_end(map)).ok()?;
            (shown && seen.seen.get(i).is_some_and(Option::is_some)).then_some((at, there))
        };
        let open = units.iter().filter_map(|&unit| {
            let ways = self.ways_across(rules, unit).ok()?;
            let ways = ways.into_iter().filter(|w| w.1).map(|w| w.0);
            let maps: Vec<usize> = ways
                .filter(|&map| self.ask_to_cross(rules, unit, map, false).0)
                .collect();
            (!maps.is_empty()).then_some((unit, maps))
        });
        crate::player::Across {
            sites: ends.filter_map(known).collect(),
            open: open.collect(),
        }
    }

    /// Everybody at the unit's x and y on any map as the original's records have them, with the slot of each.
    fn passage(&self, rules: &Rules, unit: usize) -> (Passage, Vec<usize>) {
        let (x, y) = (self.units[unit].x, without_map(self.units[unit].y));
        let mut slots = Vec::new();
        let mut riders = Vec::new();
        for map in 0..self.map.maps() {
            let stack = self.tile_stack(x, row_on(map, y));
            let first = slots.len();
            for (k, &slot) in stack.iter().enumerate() {
                let u = &self.units[slot];
                let near = |k: usize| (first + k) as i16;
                riders.push(Rider {
                    x: x as i16,
                    y: y as i16,
                    map: map as i16,
                    kind: usize::from(u.type_id),
                    owner: u.owner as i8,
                    status: 0,
                    spent: 0,
                    seen: 0xFF,
                    last: -1,
                    fuel: 0,
                    counter: 0,
                    orders: u.orders as i8,
                    // By slot; the caller of a crossing in earnest has to translate it.
                    ship: u.carrier.map_or(-1, |c| c as i16),
                    prev: if k == 0 { -1 } else { near(k - 1) },
                    next: if k + 1 == stack.len() {
                        -1
                    } else {
                        near(k + 1)
                    },
                    live: true,
                });
            }
            slots.extend(stack);
        }
        let ship = |slot: i16| slots.iter().position(|&s| s as i16 == slot);
        for rider in &mut riders {
            rider.ship = ship(rider.ship).map_or(-1, |s| s as i16);
        }
        let passage = Passage {
            units: riders,
            spots: self.spots(rules, x, y),
            current_map: map_of(self.units[unit].y),
        };
        (passage, slots)
    }

    /// The kernel's answer; with `go` it moves the units of the passage.
    fn ask_to_cross(
        &self,
        rules: &Rules,
        unit: usize,
        map: usize,
        go: bool,
    ) -> (bool, Passage, Vec<usize>) {
        let kinds: Vec<Kind> = (0..rules.unit_names().len())
            .map(|t| Kind {
                flags: rules.unit_flags(t).unwrap_or(0),
                domain: rules.unit_domain(t).unwrap_or(0) as i8,
                range: rules.unit_range(t).unwrap_or(0) as i8,
                attack: rules.unit_attack(t).unwrap_or(0) as i8,
                hold: rules.unit_hold(t).unwrap_or(0) as i8,
                role: rules.unit_role(t).unwrap_or(0) as i8,
                advanced: rules.unit_advanced_flags(t),
            })
            .collect();
        let setting = Setting {
            kinds: &kinds,
            human_mask: self.human_mask,
            on_screen: -1,
            quiet: true,
            air_huts: false,
            turn: self.turn,
            allowance: 1,
            policy_one: false,
        };
        let (mut passage, slots) = self.passage(rules, unit);
        let me = slots.iter().position(|&s| s == unit).unwrap();
        let mode = if go { 2 } else { 0 };
        let yes = cross(&mut passage, &setting, me, Some(map), mode, &mut Quiet);
        (yes, passage, slots)
    }

    /// The unit goes to `map`, one of its [`Self::ways_across`].
    pub(crate) fn cross_to(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        map: usize,
    ) -> Result<(), &'static str> {
        if !(self.units.get(unit)).is_some_and(|u| u.id != 0 && u.owner == civ) {
            return Err("not your unit");
        }
        if self.map.maps() < 2 {
            return Err(crate::several_maps::NO_SUCH_MAP);
        }
        if !self.ways_across(rules, unit)?.contains(&(map, true)) {
            return Err(NO_WAY);
        }
        if !self.let_in(rules, unit, map) {
            return Err(NOT_LET_IN);
        }
        self.go_across(rules, civ, unit, map);
        Ok(())
    }

    /// Whether the crossing `0x571fa0` lets the unit onto the map.
    pub(crate) fn let_in(&self, rules: &Rules, unit: usize, map: usize) -> bool {
        self.ask_to_cross(rules, unit, map, false).0
    }

    /// The block of the unit AI that sends a unit to another map.
    pub(crate) fn computer_way(&mut self, rules: &Rules, unit: usize, asks: &Asks) -> Step {
        let plain = |(x, y): (i16, i16)| (i32::from(x), i32::from(y));
        let distance = |a, b| self.goto_distance(plain(a), plain(b));
        let mut rng = self.combat_rng.clone();
        let step = self.ask_the_way(rules, unit, asks, |way| {
            way.step(&distance, &mut || rng.rand() as i32)
        });
        self.combat_rng = rng;
        step.unwrap_or(Step::On)
    }

    /// The map a barbarian unit crosses to now by its own ability; `rand` is the original's rand().
    pub(crate) fn barbarian_crossing(
        &self,
        rules: &Rules,
        unit: usize,
        rand: &mut dyn FnMut() -> i32,
    ) -> Option<usize> {
        let asks = Asks {
            going: false,
            goal: ((-1, -1), -1),
            expands: false,
        };
        self.ask_the_way(rules, unit, &asks, |way| way.by_itself(rand))?
    }

    fn ask_the_way<T>(
        &self,
        rules: &Rules,
        unit: usize,
        asks: &Asks,
        ask: impl FnOnce(&Way) -> T,
    ) -> Option<T> {
        let u = &self.units[unit];
        let (map, y, kind) = (map_of(u.y), without_map(u.y), usize::from(u.type_id));
        let spots: Vec<Crossing> = (self.spots(rules, u.x, y).iter())
            .map(|s| Crossing {
                tile: s.tile,
                impassable: s.impassable,
            })
            .collect();
        let off = self.spots(rules, 0, 0).first()?.tile;
        let (traveller, stack) = self.traveller(rules, unit);
        let leader = usize::try_from(self.ai_state.leader_ids[usize::from(u.owner & 7)]).ok();
        let row = leader.and_then(|l| rules.section("INITIAL_SETTINGS")?.rows.get(l));
        let home = row.and_then(|r| r.first()?.trim().parse().ok());
        let goal = |((x, y), on): ((i16, i16), i16)| {
            (x, without_map(y.max(0) as u16) as i16 | y.min(0), on)
        };
        let way = Way {
            times: Times {
                domain: traveller.domain,
                role: rules.unit_role(kind).unwrap_or(0) as i8,
                owner: u.owner,
                damage: u.damage,
                family: self.game_mode,
                turn: self.turn,
                difficulty: self.difficulty,
                home: home.unwrap_or(0),
            },
            slot: unit,
            map,
            at: (u.x as i16, y as i16),
            going: asks.going,
            goal: Some(goal(asks.goal)),
            use_site: self.links_of(rules, kind, 4) as i16,
            traveller,
            stack: &stack,
            links: &links(rules),
            sites: &self.transporters,
            spots: &spots,
            off,
            expands: asks.expands,
        };
        Some(ask(&way))
    }

    /// The menus of a person who builds a transporter with the unit.
    pub(crate) fn buildable(&self, rules: &Rules, unit: usize) -> Vec<Buildable> {
        let u = &self.units[unit];
        let tiles: Vec<[u8; 6]> = (self.spots(rules, u.x, without_map(u.y)).iter())
            .map(|s| s.tile)
            .collect();
        let site = Site {
            build: self.links_of(rules, u.type_id.into(), 3),
            links: &links(rules),
            map: map_of(u.y),
            owner: u.owner,
            tiles: &tiles,
        };
        let maps = site.maps().into_iter();
        maps.map(|(map, open)| Buildable {
            map,
            open,
            kinds: site.kinds(map),
        })
        .collect()
    }

    /// The block of the unit AI in which Settlers begin a transporter.
    pub(crate) fn computer_builds(&mut self, rules: &Rules, unit: usize, asks: Founds) -> bool {
        let u = &self.units[unit];
        let (map, y) = (map_of(u.y), without_map(u.y));
        let tiles: Vec<[u8; 6]> = (self.spots(rules, u.x, y).iter()).map(|s| s.tile).collect();
        let builder = Builder {
            site: Site {
                build: self.links_of(rules, u.type_id.into(), 3),
                links: &links(rules),
                map,
                owner: u.owner,
                tiles: &tiles,
            },
            at: (u.x as i16, y as i16),
            distance: asks.distance,
            own: asks.own,
            closed: asks.closed,
            family: self.game_mode,
            turn: self.turn,
            sites: &self.transporters,
        };
        let plain = |(x, y): (i16, i16)| (i32::from(x), i32::from(y));
        let distance = |a, b| self.goto_distance(plain(a), plain(b));
        let mut rng = self.combat_rng.clone();
        let begun = builder.begins(&distance, &mut || rng.rand() as i32);
        self.combat_rng = rng;
        if let Some((kind, to)) = begun {
            self.to_build.insert(unit, kind << 4 | to as u8);
        }
        begun.is_some()
    }

    /// The end of the work: the record, and the mark at the far end; the near one is the caller's.
    pub(crate) fn put_transporter(&mut self, (x, y): (u16, u16), to: usize, kind: u8) {
        let (map, y) = (map_of(y), without_map(y));
        let end = |map: usize| (x as i16, y as i16, map as i8);
        let new = Transporter {
            ends: [end(map), end(to)],
            tag: kind as i8,
        };
        put(&mut self.transporters, new);
        if let Some(there) = self.map.stored_index(x, row_on(to, y)) {
            let marks = &mut self.map.improvements[there];
            *marks = (*marks | 0x82) & !0x40;
        }
    }

    /// `0x572e57`, where the tile shows a transporter and has an owner: it is gone at both ends. In games on all maps only.
    pub(crate) fn take_transporter_away(&mut self, (x, y): (u16, u16)) {
        let here = self.map.stored_index(x, y).filter(|_| self.map.maps() > 1);
        let Some(here) = here.filter(|&i| self.map.improvements[i] & 0x82 == 0x82) else {
            return;
        };
        if self.map.owner[here] & 15 == 15 {
            return;
        }
        self.map.improvements[here] &= !0x82;
        let (map, y) = (map_of(y), without_map(y));
        let far = take_away(&mut self.transporters, x as i16, y as i16, map as i8);
        let far = far.and_then(|far| usize::try_from(far).ok());
        let there = far.and_then(|far| self.map.stored_index(x, row_on(far, y)));
        if let Some(there) = there {
            self.map.improvements[there] &= !0x82;
        }
    }

    /// The links that a type may build passages for (field 3), use by a transporter (4) or cross by itself (5): the Rules',
    /// or what the scenario's events have made of them.
    pub(crate) fn links_of(&self, rules: &Rules, kind: usize, field: usize) -> u16 {
        let changed = self.ways.get(&(kind as u8, field as u8));
        changed.map_or_else(|| rules.unit_map_field(kind, field), |&links| links)
    }

    /// The unit as the test `0x57393c` reads it, and the maps its stack is barred from.
    fn traveller(&self, rules: &Rules, unit: usize) -> (Traveller, Vec<u8>) {
        let u = &self.units[unit];
        let kind = usize::from(u.type_id);
        let barred = |type_id: u8| rules.unit_map_field(usize::from(type_id), 1) as u8;
        let stack = self.tile_stack(u.x, u.y);
        let stack = stack.iter().map(|&i| barred(self.units[i].type_id));
        let traveller = Traveller {
            native: self.links_of(rules, kind, 5) as i16,
            barred: barred(u.type_id),
            hold: rules.unit_hold(kind).unwrap_or(0) as i8,
            domain: rules.unit_domain(kind).unwrap_or(0) as i8,
            flags: rules.unit_advanced_flags(kind),
            owner: u.owner,
        };
        (traveller, stack.collect())
    }

    /// The crossing of a computer's unit, which also sees as far as at a step. Its Go To names a place,
    /// not a map (static: `0x607c70` is read by [`crate::ai_map_way`] alone), and so leads to the place on the new one.
    pub(crate) fn go_across_by_itself(&mut self, rules: &Rules, civ: u8, unit: usize, map: usize) {
        let u = &mut self.units[unit];
        u.goto = u.goto.map(|(x, y)| (x, row_on(map, without_map(y))));
        self.go_across(rules, civ, unit, map);
        if self.units[unit].id != 0 {
            self.see_far(rules, unit);
        }
    }

    fn go_across(&mut self, rules: &Rules, civ: u8, unit: usize, map: usize) {
        let u = &self.units[unit];
        let (kind, to) = (usize::from(u.type_id), (u.x, row_on(map, without_map(u.y))));
        let domain = rules.unit_domain(kind).unwrap_or(0);
        let village = self.village_at(rules, to.0, to.1);
        // The byte `+0x0b` ([`crate::native_ai`]) goes as at a step: cleared for all who cross, then the owner of the
        // ground there notices them; the look-about below adds the others.
        let ground = self.ground_owner(to.0, to.1);
        let group = if domain == 2 {
            self.sail(rules, unit, to)
        } else {
            self.place_at_head(&[unit], to);
            vec![unit]
        };
        self.stepped_unnoticed(&group, ground);
        if rules.unit_attack(kind).unwrap_or(0) == 0 {
            let mut stack = self.tile_stack(to.0, to.1);
            stack.retain(|&i| i != unit);
            stack.push(unit);
            self.number_stack(&stack);
        }
        self.units[unit].moved = true;
        let there = self.map.stored_index(to.0, to.1).expect("asked for");
        self.map.owner[there] = civ;
        self.wake_orders_after_move(rules, unit);
        if village && domain == 0 {
            self.enter_hut(rules, unit);
        }
        if self.units[unit].id != 0 {
            self.refresh_native_unit_notes(rules, unit, civ);
        }
        self.reveal(rules, civ);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::unit_orders::SENTRY;

    fn midgard() -> Option<(WorldState, Rules)> {
        let home = std::path::PathBuf::from(std::env::var_os("CIVTOT_HOME")?);
        let read = |rel: &str| std::fs::read(home.join(rel)).ok();
        let mut rules = tot_kit::parse_rules(&String::from_utf8_lossy(&read("Midgard/Rules.txt")?));
        crate::several_maps::add_ground(&mut rules);
        let sav = tot_kit::parse_sav(&read("Midgard/Midgard.SCN")?).unwrap();
        let mut w = crate::several_maps::boot_all_maps(&sav, 5);
        w.start_turn(&rules);
        Some((w, rules))
    }

    fn put(w: &mut WorldState, rules: &Rules, kind: usize, owner: u8, at: (u16, u16)) -> usize {
        let unit = w.spawn_unit(rules, kind, owner, at.0, at.1).unwrap();
        w.units[unit].moves_left = 9;
        unit
    }

    /// Every type at many places of all maps: where it may go, the engine's crossing leaves the units of the tile as
    /// the kernel does: who is on which map, in which order, with which orders and ship.
    #[test]
    fn the_crossing_does_what_the_kernel_does() {
        let Some((world, rules)) = midgard() else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let types = rules.unit_names().len();
        let (mut went, mut refused, mut with_cargo, mut met) = ([[0; 4]; 4], 0, 0, 0);
        for i in (0..world.map.terrain.len()).step_by(23) {
            let at = world.map.place(i);
            for kind in 0..types {
                let sea = world.map.terrain[i] == crate::movement::OCEAN_TERRAIN;
                let domain = rules.unit_domain(kind).unwrap_or(0);
                if (domain == 2) != sea && domain != 1 || (kind * 7 + i) % 5 != 0 {
                    continue;
                }
                let mut w = world.clone();
                if w.units.iter().any(|u| u.id != 0 && (u.x, u.y) == at)
                    || w.city_at(at.0, at.1).is_some()
                {
                    continue;
                }
                // Somebody of its own on the other maps, and passengers with a ship.
                for map in (0..4).filter(|&m| m != map_of(at.1) && (kind + i + m) % 3 == 0) {
                    let there = (at.0, row_on(map, without_map(at.1)));
                    let j = w.map.stored_index(there.0, there.1).unwrap();
                    if w.map.terrain[j] != crate::movement::OCEAN_TERRAIN && w.map.owner[j] == 0xF {
                        put(&mut w, &rules, 2, 1, there);
                        w.map.owner[j] = 1;
                    }
                }
                let unit = put(&mut w, &rules, kind, 1, at);
                w.map.owner[i] = 1;
                if domain == 2 && rules.unit_hold(kind).unwrap_or(0) > 0 {
                    for named in [true, false] {
                        let passenger = put(&mut w, &rules, 2, 1, at);
                        w.units[passenger].orders = SENTRY;
                        w.units[passenger].carrier = named.then_some(unit as u16);
                    }
                    let ship = [unit];
                    w.place_at_head(&ship, at);
                }
                let Ok(ways) = w.ways_across(&rules, unit) else {
                    refused += 1;
                    continue;
                };
                for (map, _) in ways.into_iter().filter(|w| w.1) {
                    let mut w = w.clone();
                    let (yes, passage, slots) = w.ask_to_cross(&rules, unit, map, true);
                    let village = w.village_at(&rules, at.0, row_on(map, without_map(at.1)));
                    assert_eq!(w.cross_to(&rules, 1, unit, map).is_ok(), yes);
                    if !yes || village {
                        refused += usize::from(!yes);
                        continue;
                    }
                    went[map_of(at.1)][map] += 1;
                    let count = |m: usize| w.tile_stack(at.0, row_on(m, without_map(at.1))).len();
                    met += usize::from(count(map) > 1);
                    for (rider, &slot) in passage.units.iter().zip(&slots) {
                        let u = &w.units[slot];
                        let say = format!("type {kind} from {at:?} to {map}, unit {slot}");
                        assert_eq!(
                            (u.x as i16, map_of(u.y) as i16),
                            (rider.x, rider.map),
                            "{say}"
                        );
                        assert_eq!(u.orders as i8, rider.orders, "{say}");
                        let ship = usize::try_from(rider.ship).ok().map(|s| slots[s] as u16);
                        assert_eq!(u.carrier, ship, "{say}");
                        with_cargo +=
                            usize::from(ship.is_some() && slot != unit && rider.map == map as i16);
                        let stack = w.tile_stack(u.x, u.y);
                        let next = stack
                            .iter()
                            .position(|&s| s == slot)
                            .and_then(|p| stack.get(p + 1));
                        assert_eq!(
                            next.copied(),
                            usize::try_from(rider.next).ok().map(|n| slots[n]),
                            "{say}"
                        );
                    }
                    assert!(w.units[unit].moves_left == 9 && w.units[unit].moved);
                    // It looks around there.
                    let u = &w.units[unit];
                    let i = w.map.stored_index(u.x, u.y).unwrap();
                    assert!(w.map.visible[i] & 2 != 0);
                }
            }
        }
        eprintln!("{went:?}, {refused} refused, {with_cargo} passengers, {met} met their own");
        // Every link of the rules was used both ways.
        assert!(
            [1, 2, 3].iter().all(|&m| went[0][m] > 0 && went[m][0] > 0),
            "{went:?}"
        );
        assert!(refused > 100 && met > 10);
    }

    /// The twelve transporters of the file, each used from both ends by a type that may, and by none that may not.
    #[test]
    fn the_transporters_of_the_file() {
        let Some((world, rules)) = midgard() else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        assert_eq!(world.transporters.len(), 12);
        let (mut used, mut marks) = (0, 0);
        for site in &world.transporters {
            for (x, y, map) in site.ends {
                let at = (x as u16, row_on(map as usize, y as u16));
                let i = world.map.stored_index(at.0, at.1).unwrap();
                let marked = world.map.improvements[i] & 0x82 == 0x82;
                marks += usize::from(marked);
                for kind in 0..rules.unit_names().len() {
                    let mut w = world.clone();
                    if w.units.iter().any(|u| u.id != 0 && (u.x, u.y) == at) {
                        continue;
                    }
                    let unit = put(&mut w, &rules, kind, 1, at);
                    w.map.owner[i] = 1;
                    let far = site.far_end(map) as usize;
                    let may = rules.unit_map_field(kind, 4) != 0;
                    match w.ways_across(&rules, unit) {
                        Ok(ways) if may && marked && ways == [(far, true)] => {
                            if w.cross_to(&rules, 1, unit, far).is_ok() {
                                assert_eq!((w.units[unit].x, map_of(w.units[unit].y)), (at.0, far));
                                used += 1;
                            }
                        }
                        Ok(_) => assert!(rules.unit_map_field(kind, 5) != 0, "type {kind}"),
                        Err(why) => assert_eq!(why, NO_WAY),
                    }
                }
            }
        }
        // One of them, at (60, 38), has no mark on either map: nobody can use it, in the original either.
        assert_eq!(marks, 22);
        assert!(used > 100);
    }

    #[test]
    fn who_cannot_cross() {
        let Some((mut w, rules)) = midgard() else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let city = w
            .cities
            .iter()
            .position(|c| c.city_id != 0 && map_of(c.y) == 0)
            .unwrap();
        let (at, owner) = (
            (w.cities[city].x, w.cities[city].y),
            w.cities[city].owner as u8 & 15,
        );
        let unit = put(&mut w, &rules, 0, owner, at);
        assert_eq!(w.ways_across(&rules, unit), Err(IN_A_CITY));
        assert_eq!(w.cross_to(&rules, owner ^ 1, unit, 2), Err("not your unit"));
        let site = w.transporters[0].ends[0];
        let at = (site.0 as u16, site.1 as u16);
        let kind = (0..80)
            .find(|&k| rules.unit_map_field(k, 4) & 1 != 0 && rules.unit_domain(k) == Some(0));
        let unit = put(&mut w, &rules, kind.unwrap(), 1, at);
        let i = w.map.stored_index(at.0, at.1).unwrap();
        w.map.owner[i] = 1;
        assert_eq!(w.ways_across(&rules, unit), Ok(vec![(2, true)]));
        assert_eq!(w.cross_to(&rules, 1, unit, 3), Err(NO_WAY));
        w.units[unit].moves_left = 0;
        assert_eq!(w.ways_across(&rules, unit), Err(SPENT));
        w.units[unit].moves_left = 3;
        // A stranger at the other end.
        let there = (at.0, row_on(2, at.1));
        put(&mut w, &rules, 2, 3, there);
        let j = w.map.stored_index(there.0, there.1).unwrap();
        w.map.owner[j] = 3;
        assert_eq!(w.ways_across(&rules, unit), Err(NO_WAY));
    }

    /// A flyer that has every link, in rules of our own: Midgard's types reach one map each by themselves, and are
    /// barred from none they reach.
    #[test]
    fn several_maps_to_choose_from() {
        let Some((mut w, mut rules)) = midgard() else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let kind = (0..80).find(|&k| rules.unit_domain(k) == Some(1)).unwrap();
        let field = |rules: &mut Rules, at: usize, text: &str| {
            let rows = &mut rules.sections.get_mut("UNITS_ADVANCED").unwrap().rows;
            rows[kind][at] = text.into();
        };
        field(&mut rules, 1, "0");
        field(&mut rules, 5, "111111");
        let at = (0..w.map.surface())
            .map(|i| w.map.place(i))
            .find(|&(x, y)| {
                (0..4).all(|m| {
                    let i = w.map.stored_index(x, row_on(m, y)).unwrap();
                    w.map.owner[i] == 0xF && w.map.improvements[i] == 0
                })
            })
            .unwrap();
        let unit = put(&mut w, &rules, kind, 1, at);
        assert_eq!(
            w.ways_across(&rules, unit),
            Ok(vec![(1, true), (2, true), (3, true)])
        );
        // Somebody's city without a unit: the choice is closed, though the crossing itself would let it in.
        let city = w
            .cities
            .iter()
            .position(|c| c.city_id != 0 && map_of(c.y) == 2)
            .unwrap();
        (w.cities[city].x, w.cities[city].y) = (at.0, row_on(2, at.1));
        let i = w.map.stored_index(at.0, row_on(2, at.1)).unwrap();
        (w.map.improvements[i], w.map.owner[i]) = (2, 3);
        assert_eq!(
            w.ways_across(&rules, unit),
            Ok(vec![(1, true), (2, false), (3, true)])
        );
        assert!(w.ask_to_cross(&rules, unit, 2, false).0);
        assert_eq!(w.cross_to(&rules, 1, unit, 2), Err(NO_WAY));
        assert_eq!(w.clone().cross_to(&rules, 1, unit, 3), Ok(()));
        // Barred from the first map its links lead to: the original then refuses all of them.
        field(&mut rules, 1, "1110");
        assert_eq!(w.ways_across(&rules, unit), Err(NO_WAY));
    }

    /// Who has noticed the unit, in a game the original's AI plays: nobody but the owner of the ground it comes to and
    /// who looks on there, as the kernel's byte `+0x0b` has it.
    #[test]
    fn a_crossing_is_noticed_as_a_step_is() {
        let Some((mut w, rules)) = midgard() else {
            eprintln!("skipping: Midgard not installed");
            return;
        };
        let mut ai = crate::native_ai::NativeAi::new(9);
        ai.civs = 1 << 3;
        w.native_ai = Some(Box::new(ai));
        let site = w.transporters[1].ends[0];
        let at = (site.0 as u16, site.1 as u16);
        let there = (at.0, row_on(2, at.1));
        let [i, j] = [at, there].map(|(x, y)| w.map.stored_index(x, y).unwrap());
        w.map.owner[i] = 1;
        let kind =
            |k: &usize| rules.unit_map_field(*k, 4) & 1 != 0 && rules.unit_domain(*k) == Some(0);
        let kind = (0..80).find(kind).unwrap();
        let unit = put(&mut w, &rules, kind, 1, at);
        // A city of civ 3 without a unit lets it in (`0x571fa0`), and notices it.
        for city in [false, true] {
            let mut w = w.clone();
            if city {
                let k = w
                    .cities
                    .iter()
                    .position(|c| c.city_id != 0 && map_of(c.y) == 2)
                    .unwrap();
                (w.cities[k].x, w.cities[k].y, w.cities[k].owner) = (there.0, there.1, 3);
                (w.map.improvements[j], w.map.owner[j]) = (2, 3);
            }
            w.set_noticed(unit, 0b1110_0100);
            let (yes, passage, slots) = w.ask_to_cross(&rules, unit, 2, true);
            assert!(yes);
            let rider = &passage.units[slots.iter().position(|&s| s == unit).unwrap()];
            assert_eq!(rider.seen, if city { 1 << 3 } else { 0 });
            assert_eq!(w.noticed_by(&rules, unit), 0b1110_0100);
            w.cross_to(&rules, 1, unit, 2).unwrap();
            assert_eq!(w.noticed_by(&rules, unit), rider.seen, "city {city}");
        }
    }
}
