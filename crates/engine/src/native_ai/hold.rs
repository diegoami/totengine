//! Holding objective cities: a setting of a civ's character ([`crate::character`]). **Engine policy, ours: the
//! original has nothing of the kind.** No line of it runs for a civ without the setting.
//!
//! A sheet names how many defenders an objective city is to have and by what means ([`Hold`]). After the
//! civ's strategy pass and before its units move, for each such city, or with `near` only for one that has
//! an enemy's soldier within three steps:
//!
//! * `stay`: the best defenders inside, as many as wanted, are taken out of the turn's unit loop and
//!   stand fortified. The rest of the garrison is the unit AI's as ever.
//! * `build`: where they are too few, the city builds a defender next, unless it is building a land soldier
//!   already. The shields are kept as after a person's change of production.
//! * `send`: where they are too few, soldiers of the same landmass within six steps are sent, the nearest
//!   first, by the order the original's call for help writes. A city lets go whom it does not need itself.
//!
//! The ported pass, the unit AI and the chooser are not touched: this comes after the one and before the others.

use crate::character::Hold;
use crate::reinforce::MISSION;
use crate::unit_orders::{FORTIFIED, FORTIFYING};
use crate::{City, WorldState};
use tot_kit::Rules;

/// City flags: an objective, which counts one, and a major objective, which counts three.
const OBJECTIVE: u32 = 0x0400_0000;
const MAJOR: u32 = 0x1000_0000;
/// The type roles of those who attack and those who defend.
const ATTACK: u8 = 0;
const DEFEND: u8 = 1;
/// How many steps away an enemy is near, and a friend can be sent for.
const NEAR: i32 = 3;
const CALL: i32 = 6;

/// A soldier on land: no Settlers, envoys, ships or aircraft.
fn soldier(rules: &Rules, type_id: usize) -> bool {
    rules.unit_domain(type_id) == Some(0)
        && matches!(rules.unit_role(type_id), Some(ATTACK | DEFEND))
        && rules.unit_defense(type_id).unwrap_or(0) > 0
}

/// What a type is worth behind walls.
fn worth(rules: &Rules, type_id: usize) -> u32 {
    rules.unit_defense(type_id).unwrap_or(0) * rules.unit_hits(type_id).unwrap_or(1)
}

/// The defenders a city is to have. As ToTPP counts them, the ordinary flag goes first.
fn wanted(hold: Hold, city: &City) -> usize {
    usize::from(match city.flags {
        f if f & OBJECTIVE != 0 => hold.minor,
        f if f & MAJOR != 0 => hold.major,
        _ => 0,
    })
}

impl WorldState {
    /// The civ's posts for this turn, and help where defenders are short.
    pub(super) fn hold_cities(&mut self, rules: &Rules, civ: u8) {
        let Some(hold) = self.cast.of(usize::from(civ)).hold else {
            return;
        };
        let (mut posts, mut short) = (Vec::new(), Vec::new());
        for index in 0..self.cities.len() {
            let city = &self.cities[index];
            let at = (city.x, city.y);
            if city.city_id == 0 || city.owner & 15 != u16::from(civ) {
                continue;
            }
            let wanted = wanted(hold, city);
            if wanted == 0 || hold.near && !self.enemy_near(rules, civ, at) {
                continue;
            }
            let inside = self.defenders(rules, civ, at);
            if inside.len() < wanted {
                short.push((index, wanted - inside.len()));
                if hold.build {
                    self.build_a_defender(rules, index);
                }
            }
            if hold.stay {
                posts.extend(inside.into_iter().take(wanted));
            }
        }
        if hold.send {
            self.send_defenders(rules, civ, hold, &posts, &short);
        }
        for &unit in &posts {
            let u = &mut self.units[unit];
            u.goto = None;
            if u.orders != FORTIFIED {
                u.orders = FORTIFYING;
            }
        }
        let posts = posts.into_iter().map(|u| (u, self.units[u].id)).collect();
        if let Some(ai) = &mut self.native_ai {
            ai.posts = posts;
        }
    }

    /// Whether the unit has a post this turn. The loop passes it by.
    pub(super) fn keeps_a_post(&self, unit: usize) -> bool {
        (self.native_ai.as_ref()).is_some_and(|ai| ai.posts.contains(&(unit, self.units[unit].id)))
    }

    /// Whether an armed land unit of the barbarians, or of a civ it is at war with, is near.
    fn enemy_near(&self, rules: &Rules, civ: u8, at: (u16, u16)) -> bool {
        let war = |other: u8| {
            let word = self.diplomacy[usize::from(civ)][usize::from(other & 7)];
            other == 0 || word & super::relations::WAR != 0
        };
        self.units.iter().any(|u| {
            let kind = usize::from(u.type_id);
            (u.id != 0 && u.owner != civ && war(u.owner))
                && rules.unit_attack(kind).unwrap_or(0) > 0
                && rules.unit_domain(kind) == Some(0)
                && self.steps_apart(at, (u.x, u.y)) <= NEAR
        })
    }

    fn steps_apart(&self, a: (u16, u16), b: (u16, u16)) -> i32 {
        let tile = |(x, y): (u16, u16)| (i32::from(x), i32::from(y));
        self.half_distance(tile(a), tile(b))
    }

    /// The soldiers of the civ on a tile, the best defenders first: by type, then veterans, then the unhurt.
    fn defenders(&self, rules: &Rules, civ: u8, at: (u16, u16)) -> Vec<usize> {
        let mut out: Vec<usize> = (self.units.iter().enumerate())
            .filter(|(_, u)| u.id != 0 && u.owner == civ && (u.x, u.y) == at)
            .filter(|(_, u)| u.carrier.is_none() && soldier(rules, usize::from(u.type_id)))
            .map(|(slot, _)| slot)
            .collect();
        out.sort_by_key(|&slot| {
            let u = &self.units[slot];
            let worth = worth(rules, usize::from(u.type_id));
            (std::cmp::Reverse((worth, u.veteran)), u.damage, slot)
        });
        out
    }

    /// Whether the civ knows the advance that ends the type.
    fn outdated(&self, rules: &Rules, civ: u8, type_id: usize) -> bool {
        (rules.unit_until_raw(type_id))
            .and_then(|until| rules.advance_slot(until))
            .is_some_and(|advance| self.knows_advance_native(civ, advance))
    }

    fn build_a_defender(&mut self, rules: &Rules, index: usize) {
        let city = &self.cities[index];
        let (old, civ) = (city.building, (city.owner & 15) as u8);
        if usize::try_from(old).is_ok_and(|kind| soldier(rules, kind)) {
            return;
        }
        // The best that defends, then the cheapest.
        let best = (0..rules.unit_names().len().min(63))
            .filter(|&t| soldier(rules, t) && rules.unit_role(t) == Some(DEFEND))
            .filter(|&t| self.can_build_unit(rules, civ, t) && !self.outdated(rules, civ, t))
            .min_by_key(|&t| {
                let cost = rules.unit_cost(t).unwrap_or(u32::MAX);
                (std::cmp::Reverse(worth(rules, t)), cost, t)
            });
        let Some(best) = best else { return };
        let penalty = rules.cosmic_row(18).unwrap_or(50) as u8;
        let stored = city.shield_box as i16;
        let kept = crate::city_production::retained_shields(
            old,
            best as i8,
            stored,
            self.difficulty,
            penalty,
        );
        let city = &mut self.cities[index];
        (city.building, city.shield_box) = (best as i8, kept as u16);
        self.track_production_change(index, old);
        self.tally(|t| t.defenders_asked += 1);
    }

    /// `short`: the cities in need, each with the number of defenders missing.
    fn send_defenders(
        &mut self,
        rules: &Rules,
        civ: u8,
        hold: Hold,
        posts: &[usize],
        short: &[(usize, usize)],
    ) {
        let land = |w: &Self, (x, y): (u16, u16)| {
            let tile = w.map.stored_index(x, y);
            tile.map(|i| w.map.landmass[i])
        };
        let ready = |w: &Self, slot: usize| w.units[slot].moves_left > 0 && !posts.contains(&slot);
        // Whoever stands in the open, and in the cities those they can spare: one always stays.
        let mut free: Vec<usize> = (self.units.iter().enumerate())
            .filter(|(_, u)| u.id != 0 && u.owner == civ && u.carrier.is_none())
            .filter(|(_, u)| soldier(rules, usize::from(u.type_id)))
            .filter(|(_, u)| self.city_at(u.x, u.y).is_none())
            .map(|(slot, _)| slot)
            .collect();
        for city in &self.cities {
            if city.city_id != 0 && city.owner & 15 == u16::from(civ) {
                let inside = self.defenders(rules, civ, (city.x, city.y));
                free.extend(inside.into_iter().skip(wanted(hold, city).max(1)));
            }
        }
        free.retain(|&slot| ready(self, slot));
        for &(city, missing) in short {
            let at = (self.cities[city].x, self.cities[city].y);
            // Those already on their way count.
            let before = free.len();
            free.retain(|&slot| self.units[slot].goto != Some(at));
            let missing = missing.saturating_sub(before - free.len());
            let mut near: Vec<(i32, usize)> = (free.iter())
                .map(|&slot| (slot, (self.units[slot].x, self.units[slot].y)))
                .filter(|&(_, from)| land(self, from) == land(self, at))
                .map(|(slot, from)| (self.steps_apart(from, at), slot))
                .filter(|&(steps, _)| steps <= CALL)
                .collect();
            near.sort_unstable();
            let go: Vec<usize> = near.into_iter().map(|n| n.1).take(missing).collect();
            free.retain(|slot| !go.contains(slot));
            self.order_reinforcements(&go, at);
            for slot in go {
                self.memory_mut(slot).mission = MISSION;
                self.tally(|t| t.defenders_sent += 1);
            }
        }
    }
}

#[cfg(test)]
mod tests;
