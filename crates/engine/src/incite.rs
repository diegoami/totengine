//! Incite a Revolt (#566): the Diplomat family's last priced mission, ported from the handler
//! `0x4a7596` of the mission routine `0x4a53ab`, with the palace distance `0x4a4d03`, the
//! transfer `0x4a4e19` and the Spy escape `0x4a46c6` ([`crate::steal`]).
//!
//! Native-verified (`tools/incite_check.py`, `docs/evidence/incite-vectors.txt`, evidence
//! §Incite a Revolt, 2,000 contexts of the whole routine from its first instruction). The
//! handler:
//!
//! 1. **Gates.** A victim under government 6 (Democracy) cannot be incited: nothing happens
//!    (a human is told). The distance from the thief's tile to the victim's nearest Palace city
//!    (`0x4a4d03`, capped at 16) must exceed 1: otherwise a human is refused and a computer
//!    thief falls back to Steal Technology.
//! 2. **The price.** The victim's government 3 (Communism) caps the distance at 10, a Courthouse
//!    halves it, then `((victim gold + 1000) / (distance + 3)) * signed city size`, 30000
//!    when negative, halved by the city's disorder flag (`+0x06` bit 0), by the city's tile
//!    holding no units (`0x57054f < 0`) and by the city being a former city of the thief
//!    (`+0x0c`), and cut by a third (a veteran Spy) or a sixth (any other Spy).
//! 3. **The deal.** A computer thief needs twice the price in gold and no treaty bits `0xe`,
//!    else it falls back to Steal Technology, and pays once. A human is offered the price
//!    menu: pay, and (under a treaty bits `0xe`, price at most 15000, gold covering twice) pay
//!    twice; with less gold than the price nothing is offered.
//! 4. **The payment** `price * choice`, the thief civ's word `+0x1c` plus 2, the escape
//!    `0x4a46c6(unit, 0, 0)`, then for a plain payment the incident `0x4a411a(thief, victim)`
//!    (reported in [`Outcome::incident`]), or for the double one the victim's treaty bit `0x10`
//!    toward the thief and the city's former owner set to the thief.
//! 5. **The transfer** `0x4a4e19(city, thief, choice)`: the 21 tiles around the city are shown
//!    to and remembered by the thief; every unit of the victim on the city's tile, or beside it
//!    off a city tile, changes hands (home city = the city, movement restored, orders cleared
//!    unless 1 or 2, the tile marked as the new owner's); the capture routine `0x53c765`
//!    follows.
//!
//! **Not ported:** the capture dispatcher `0x53c765` (civil war, capital relocation, the
//! owner's notices; it runs recorded in the probe). Engine policy: the city keeps its size,
//! buildings and production, changes owner, and the victim's units supported by it are
//! disbanded as in a conquest ([`WorldState::displace_city_units`]); a plain payment begins with
//! MAKEAGGRESSION as the capture routine's first act does (modes below 2). The per-type unit
//! counts (`0x5f6980`) are not modelled. Not ported either: the human-facing dialogs, the
//! network item.

use tot_kit::Rules;

use crate::diplomat::{Answers, Detail, Outcome, INCITE_REVOLT, SPY_TYPE, STEAL_TECHNOLOGY};
use crate::WorldState;

/// `@IMPROVE` ids the handler reads.
const PALACE: usize = 1;
const COURTHOUSE: usize = 7;
/// Government byte of a Democracy and of a Communism.
const DEMOCRACY: u8 = 6;
const COMMUNISM: u8 = 3;
/// City flag: civil disorder (`+0x06` bit 0), halves the price.
const DISORDER: u32 = 0x01;
/// The price above which the double payment is not offered.
const DOUBLE_LIMIT: i32 = 15000;
/// Treaty bits that make the mission an incident.
const INCIDENT_BITS: u32 = 0x0e;

/// Why Incite a Revolt did not go to a price.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// The victim is a Democracy.
    Democracy,
    /// The victim's Palace is within one tile of the thief.
    TooClose,
    /// The human thief cannot pay the price.
    Poor { price: i32 },
}

/// What a human is offered (the price menu `0x4a78f0`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Quote {
    pub price: i32,
    /// Paying twice (choice 2) is offered: no incident.
    pub twice: bool,
}

impl WorldState {
    /// `0x4a4d03(victim, x, y)`: the distance to the victim's nearest Palace city, at most 16.
    pub(crate) fn palace_distance(&self, victim: u8, x: u16, y: u16) -> i32 {
        let w2 = 2 * self.map.stored_w as i32;
        let flat = self.game_flags & 0x8000 != 0;
        self.cities
            .iter()
            .filter(|c| {
                c.city_id != 0
                    && c.map_id == 0
                    && (c.owner & 0x0f) as u8 == victim
                    && c.buildings[PALACE / 8] & (1 << (PALACE % 8)) != 0
            })
            .map(|c| {
                crate::placement::diamond_distance(
                    w2,
                    flat,
                    i32::from(c.x),
                    i32::from(c.y),
                    i32::from(x),
                    i32::from(y),
                )
            })
            .fold(16, i32::min)
    }

    /// Whether a treaty of the two makes a revolt an incident.
    pub(crate) fn forbids_harm(&self, civ: u8, other: u8) -> bool {
        self.treaty_word(civ, other) & INCIDENT_BITS != 0
    }

    /// The price of inciting `city` (`0x4a7673`..`0x4a7840`) for the thief `unit`, or why the
    /// mission goes no further.
    pub(crate) fn incite_price(&self, unit: usize, city: usize) -> Result<i32, Refusal> {
        let u = &self.units[unit];
        let civ = u.owner;
        let c = &self.cities[city];
        let victim = (c.owner & 0x0f) as u8;
        if self.governments[usize::from(victim & 7)] == DEMOCRACY {
            return Err(Refusal::Democracy);
        }
        let mut distance = self.palace_distance(victim, u.x, u.y);
        if distance <= 1 {
            return Err(Refusal::TooClose);
        }
        if self.governments[usize::from(victim & 7)] == COMMUNISM {
            distance = distance.min(10);
        }
        if c.buildings[COURTHOUSE / 8] & (1 << (COURTHOUSE % 8)) != 0 {
            distance /= 2;
        }
        let gold = self.treasury[usize::from(victim & 7)];
        let size = i32::from(c.size as u8 as i8);
        let mut price = (gold.wrapping_add(1000) / (distance + 3)).wrapping_mul(size);
        if price < 0 {
            price = 30000;
        }
        if c.flags & DISORDER != 0 {
            price /= 2;
        }
        // 0x57054f(city tile) < 0: the tile holds no units, or has no owner.
        if self.tile_occupant(c.x, c.y).is_none_or(|o| o == 0x0f) {
            price /= 2;
        }
        if c.original_owner == civ {
            price /= 2;
        }
        if u.type_id == SPY_TYPE {
            price -= price / if u.veteran { 3 } else { 6 };
        }
        Ok(price)
    }

    /// The human thief's price menu: what is offered, or why nothing is.
    pub fn incite_quote(&self, unit: usize, city: usize) -> Result<Quote, Refusal> {
        let price = self.incite_price(unit, city)?;
        let civ = self.units[unit].owner;
        let victim = (self.cities[city].owner & 0x0f) as u8;
        let gold = self.treasury[usize::from(civ & 7)];
        if gold < price {
            return Err(Refusal::Poor { price });
        }
        let incident = self.treaty_word(civ, victim) & INCIDENT_BITS != 0;
        Ok(Quote {
            price,
            twice: incident && gold >= price.wrapping_add(price) && price <= DOUBLE_LIMIT,
        })
    }

    /// The human `civ`'s pick from Incite a Revolt's price menu (see
    /// [`WorldState::incite_quote`]): `choice` 1 pays, 2 pays twice, `unit` stands next to the
    /// foreign `city` with movement left and the Spy Options menu offers the mission.
    pub fn incite_order(
        &mut self,
        rules: &Rules,
        civ: u8,
        unit: usize,
        city: usize,
        choice: u8,
    ) -> Result<Outcome, &'static str> {
        let u = self
            .units
            .get(unit)
            .filter(|u| u.id != 0 && u.owner == civ)
            .ok_or("not your unit")?;
        if u.moves_left == 0 {
            return Err("no moves left");
        }
        let c = self
            .cities
            .get(city)
            .filter(|c| c.city_id != 0)
            .ok_or("no such city")?;
        let to = (c.x, c.y);
        if !self.adjacent((u.x, u.y), to) || self.diplomat_target(rules, unit, to) != Some(city) {
            return Err("no diplomat next to that foreign city");
        }
        if !self
            .diplomat_menu(rules, civ, unit, city)
            .offers(INCITE_REVOLT)
        {
            return Err("that mission is not on the menu");
        }
        if !(1..=2).contains(&choice) {
            return Err("pay once or twice");
        }
        let answers = Answers {
            incite: choice,
            nuke: true,
            pick: -1,
            run_incident: true,
            ..Answers::SURE
        };
        self.apply_diplomat_mission(rules, unit, city, INCITE_REVOLT, answers)
    }

    /// The handler `0x4a7596`, with the CRT `rand()` supplied: see the module comment.
    pub(crate) fn incite_revolt(
        &mut self,
        rules: &Rules,
        unit: usize,
        city: usize,
        answers: Answers,
        rand: &mut dyn FnMut() -> u32,
    ) -> Result<Outcome, &'static str> {
        let civ = self.units[unit].owner;
        let victim = (self.cities[city].owner & 0x0f) as u8;
        let human = self.is_human(civ);
        let done = |detail: Detail, incident: Option<u8>| Outcome {
            mission: INCITE_REVOLT,
            used_up: false,
            owner_told: false,
            detail,
            incident,
        };
        let refused = |why| Ok(done(Detail::IncitePrevented(why), None));
        let price = match self.incite_price(unit, city) {
            Ok(price) => price,
            Err(Refusal::TooClose) if !human => {
                return self.run_mission(rules, unit, city, STEAL_TECHNOLOGY, answers, rand);
            }
            Err(why) => return refused(why),
        };
        let gold = self.treasury[usize::from(civ & 7)];
        let incident = self.treaty_word(civ, victim) & INCIDENT_BITS != 0;
        let choice: i32 = if human {
            let Ok(quote) = self.incite_quote(unit, city) else {
                return refused(Refusal::Poor { price });
            };
            let pick = i32::from(answers.incite);
            if pick == 1 || (pick == 2 && quote.twice) {
                pick
            } else {
                return Ok(done(Detail::Declined, None));
            }
        } else {
            let twice = price.wrapping_add(price);
            if gold < twice || incident || twice < 0 {
                return self.run_mission(rules, unit, city, STEAL_TECHNOLOGY, answers, rand);
            }
            1
        };
        let paid = price.wrapping_mul(choice);
        let thief = &mut self.treasury[usize::from(civ & 7)];
        *thief = thief.wrapping_sub(paid);
        let word = &mut self.ai_state.civ_word_1c[usize::from(civ & 7)];
        *word = word.wrapping_add(2);
        let escape = self.spy_escape(rules, unit, 0, 0, rand);
        let mut reported = None;
        if choice == 1 {
            reported = Some(victim);
            if answers.run_incident {
                // `0x4a7b5e`: the incident comes before the transfer, whose capture routine
                // declares the war.
                self.apply_loss_incident(rules, civ, victim, rand);
                reported = None;
            }
        }
        if choice == 2 {
            self.diplomacy[usize::from(victim & 7)][usize::from(civ & 7)] |= 0x10;
            self.cities[city].original_owner = civ;
        }
        self.incite_transfer(rules, city, civ, choice);
        Ok(Outcome {
            mission: INCITE_REVOLT,
            used_up: escape.lost,
            owner_told: self.is_human(victim),
            detail: Detail::Incited {
                paid,
                escaped: !escape.lost,
            },
            incident: reported,
        })
    }

    /// `0x4a4e19(city, new_owner, mode)`: the tiles, the units and the capture routine.
    fn incite_transfer(&mut self, rules: &Rules, city: usize, new_owner: u8, mode: i32) {
        let (x, y) = (self.cities[city].x, self.cities[city].y);
        let victim = (self.cities[city].owner & 0x0f) as u8;
        let width = 2 * self.map.stored_w as i32;
        let flat = self.game_flags & 0x8000 != 0;
        for k in 0..21 {
            let mut tx = i32::from(x) + crate::yields::RADIUS_DX[k];
            if !flat {
                if tx < 0 {
                    tx += width;
                } else if tx >= width {
                    tx -= width;
                }
            }
            let ty = i32::from(y) + crate::yields::RADIUS_DY[k];
            if tx < 0 || ty < 0 || tx >= width {
                continue;
            }
            let Some(i) = self.map.stored_index(tx as u16, ty as u16) else {
                continue;
            };
            // 0x5711c9: the new owner sees the tile; 0x57027a: and remembers it as it is.
            self.map.visible[i] |= 1 << new_owner;
            let now = self.map.improvements[i];
            if let Some(cell) = self
                .map
                .known_improvements
                .get_mut(usize::from(new_owner).wrapping_sub(1))
                .and_then(|known| known.get_mut(i))
            {
                *cell = now;
            }
        }
        for k in (0..self.units.len()).rev() {
            let u = &self.units[k];
            if u.id == 0 || u.owner != victim {
                continue;
            }
            let d = crate::placement::diamond_distance(
                width,
                flat,
                i32::from(u.x),
                i32::from(u.y),
                i32::from(x),
                i32::from(y),
            );
            if d > 1 {
                continue;
            }
            // 0x57042e < 0: beside the city, the tile must not be a city tile.
            if d != 0 && self.tile_owner_of_city(u.x, u.y) {
                continue;
            }
            let allowance =
                self.movement_allowance(rules, usize::from(u.type_id), new_owner, u.damage);
            let u = &mut self.units[k];
            u.owner = new_owner;
            u.home = city as u16;
            u.moves_left = allowance;
            if u.orders != 1 && u.orders != 2 {
                u.orders = 0xff;
            }
            let at = (u.x, u.y);
            if let Some(i) = self.map.stored_index(at.0, at.1) {
                self.map.owner[i] = new_owner & 0x0f;
            }
        }
        // The capture routine 0x53c765 with the choice as its mode (`capture_for_incite`).
        self.capture_for_incite(rules, city, new_owner, mode);
    }

    /// `0x57042e(x, y) >= 0`: a city tile that has an owner.
    fn tile_owner_of_city(&self, x: u16, y: u16) -> bool {
        self.city_at(x, y).is_some()
    }
}

#[cfg(test)]
mod tests {
    use crate::steal::tests::{hex, list, num, rules_of, world_of};

    use super::*;

    /// The probe's 2,000 contexts of the whole mission routine (`tools/incite_check.py`): the
    /// gates, the price, the deal, the payment and the escape, the transfer's tiles and units,
    /// and the fallbacks to Steal Technology, with the recorded `rand()` draws.
    #[test]
    fn native_incite_vectors() {
        let text = include_str!("../../../docs/evidence/incite-vectors.txt");
        let mut worlds = std::collections::HashMap::new();
        for line in text.lines().filter(|l| l.starts_with("# world ")) {
            let f: Vec<&str> = line.split(' ').collect();
            worlds.insert(
                num(f[2]) as usize,
                (
                    f[3].chars().map(|c| c == '1').collect::<Vec<_>>(),
                    f[4].split(',').map(num).collect::<Vec<_>>(),
                    f[5].split(',').map(str::to_string).collect::<Vec<_>>(),
                ),
            );
        }
        let (mut ran, mut moved, mut fell_back, mut prevented, mut declined) = (0, 0, 0, 0, 0);
        let (mut twice, mut human_paid) = (0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let o: Vec<&str> = output.split(' ').collect();
            let (civ, owner) = (num(f[0]) as u8, num(f[1]) as u8);
            let human = num(f[2]) as u8;
            let exempt: Vec<i64> = f[18].split('+').map(num).collect();
            let rules = rules_of(&worlds[&(num(f[19]) as usize)], &exempt);
            let draws: Vec<u32> = f[31].split('+').map(|d| d.parse().unwrap()).collect();
            let items = list(o[0], num);
            let dispatched = list(o[1], num);
            let mut feed = draws.iter().copied().cycle();
            let mut used = 0;
            let mut rand = || {
                used += 1;
                feed.next().unwrap()
            };
            let treaty = hex(f[7]);
            let at_screen = human & (1 << civ) != 0 && num(f[3]) == i64::from(civ);
            let flags = hex(f[23]);
            let first = if at_screen {
                if !items.contains(&num(f[32])) {
                    assert!(dispatched.is_empty(), "{line}");
                    continue;
                }
                num(f[32]) as u8
            } else {
                crate::diplomat::computer_choice(
                    &crate::diplomat::ChoiceInputs {
                        spy: num(f[4]) == i64::from(crate::diplomat::SPY_TYPE),
                        treaty: treaty | 1,
                        difficulty: num(f[11]) as u8,
                        owner_word: num(f[13]) as i16,
                        owner_government: num(f[14]) as u8,
                        stolen: flags & crate::diplomat::CITY_STOLEN != 0,
                    },
                    &mut rand,
                )
            };
            assert_eq!(i64::from(first), dispatched[0], "{line}");
            if dispatched[0] != i64::from(INCITE_REVOLT) {
                continue;
            }
            let mut w = world_of(&f, line);
            let map_height = num(f[45]) as usize;
            w.map.stored_h = map_height;
            for i in 0..w.map.improvements.len() {
                w.map.improvements[i] = 0x04;
            }
            for u in &mut w.units {
                u.home = crate::NO_HOME;
                u.orders = 0;
            }
            let (ux, uy) = f[43].split_once(':').unwrap();
            (w.units[0].x, w.units[0].y) = (num(ux) as u16, num(uy) as u16);
            // The target city: size byte, former owner, Palace, Courthouse.
            w.cities[0].size = num(f[24]) as u16;
            w.cities[0].original_owner = num(f[40]) as u8;
            if f[25] == "1" {
                w.cities[0].buildings[0] |= 1 << 1;
            }
            if f[41] == "1" {
                w.cities[0].buildings[0] |= 1 << 7;
            }
            let (cx, cy) = f[49].split_once(':').unwrap();
            let (cx, cy) = (num(cx) as u16, num(cy) as u16);
            (w.cities[0].x, w.cities[0].y) = (cx, cy);
            for u in w.units.iter_mut().skip(1) {
                (u.x, u.y) = (cx, cy);
            }
            let at = w.map.stored_index(cx, cy).unwrap();
            // 0x57054f: the owner nibble of a tile that holds units; a nibble of 15 is none.
            match num(f[42]) {
                -1 if draws[0] & 1 == 1 => {
                    w.map.improvements[at] |= 1;
                    w.map.owner[at] = 15;
                }
                -1 => {}
                nibble => {
                    w.map.improvements[at] |= 1;
                    w.map.owner[at] = nibble as u8;
                }
            }
            w.treasury[usize::from(civ)] = num(f[39]) as i32;
            w.treasury[usize::from(owner)] = num(f[38]) as i32;
            w.governments[usize::from(owner)] = num(f[14]) as u8;
            w.ai_state.civ_word_1c[usize::from(civ)] = num(f[48]) as i16;
            // The victim's other cities.
            let template = w.cities[0].clone();
            let mut slot = w.cities.iter().rposition(|c| c.city_id != 0).unwrap() + 1;
            for (k, v) in list(f[44], |s| s.to_string()).iter().enumerate() {
                let p: Vec<i64> = v.split(':').map(num).collect();
                if w.cities.len() <= slot {
                    w.cities.push(template.clone());
                }
                let c = &mut w.cities[slot];
                *c = template.clone();
                (c.city_id, c.owner, c.x, c.y, c.map_id) = (
                    1100 + k as u32,
                    u16::from(owner),
                    p[0] as u16,
                    p[1] as u16,
                    0,
                );
                c.size = 3;
                c.buildings = [0; 5];
                c.flags = 0;
                if p[2] == 1 {
                    c.buildings[0] |= 1 << 1;
                }
                slot += 1;
            }
            // The bystanders around the city (some on a city tile).
            let unit_template = w.units[1.min(w.units.len() - 1)].clone();
            let mut city_tiles = Vec::new();
            for (k, b) in list(f[46], |s| s.to_string()).iter().enumerate() {
                let p: Vec<i64> = b.split(':').map(num).collect();
                let mut u = unit_template.clone();
                u.id = 300 + k as u32;
                u.type_id = p[0] as u8;
                u.x = p[1] as u16;
                u.y = p[2] as u16;
                u.orders = p[3] as u8;
                u.owner = p[4] as u8;
                u.veteran = p[5] == 1;
                u.home = 200;
                u.moves_left = 1;
                u.stack_pos = 0;
                if p[6] == 1 {
                    city_tiles.push((u.x, u.y));
                }
                w.units.push(u);
            }
            for (x, y) in city_tiles {
                if w.city_at(x, y).is_some() {
                    continue;
                }
                if w.cities.len() <= slot {
                    w.cities.push(template.clone());
                }
                let c = &mut w.cities[slot];
                *c = template.clone();
                (c.city_id, c.owner, c.x, c.y, c.map_id) =
                    (1200 + slot as u32, u16::from(owner), x, y, 0);
                c.buildings = [0; 5];
                slot += 1;
            }
            w.treaty_set(civ, owner, 1);
            let before: Vec<(u8, u8)> = w.units.iter().map(|u| (u.owner, u.orders)).collect();
            let answers = Answers {
                run_incident: false,
                incident: f[33] == "1",
                hard: f[34] == "1",
                specific: num(f[35]) as i32,
                incite: num(f[37]).clamp(0, 9) as u8,
                nuke: true,
                pick: -1,
            };
            let gold_before = w.treasury[usize::from(civ)];
            let victim_before = w.treasury[usize::from(owner)];
            let palaces = |w: &crate::WorldState| {
                w.cities
                    .iter()
                    .skip(1)
                    .filter(|c| c.city_id != 0 && c.has_building(1))
                    .count()
            };
            let palaces_before = palaces(&w);
            let raw_loot = crate::capture::loot(
                w.cities[0].size,
                victim_before,
                w.ai_state.population[usize::from(owner)],
            );
            let result = w.run_mission(&rules, 0, 0, first, answers, &mut rand);
            ran += 1;
            let out = result.expect(line);
            let calls = o[11];
            let mut plunder = 0;
            assert_eq!(used, num(o[3]), "draws {line}");
            let captured = calls.contains("capture:");
            let escape_deleted = calls.contains("delete:0");
            match out.detail {
                Detail::Incited { paid, escaped } => {
                    moved += 1;
                    assert!(captured, "{line}");
                    assert_eq!(escaped, !escape_deleted, "{line}");
                    // The dispatcher's loot (`0x53adc6`, any mode) moves from the victim to the new owner;
                    // the probe replaced the dispatcher, so it is not in the native record.
                    // The Palace relocation may take 1000 from the victim first.
                    let delta = victim_before.wrapping_sub(w.treasury[usize::from(owner)]);
                    let cost = if palaces(&w) > palaces_before {
                        1000
                    } else {
                        0
                    };
                    plunder = delta - cost;
                    assert_eq!(
                        plunder,
                        raw_loot.clamp(0, (victim_before - cost).max(0)),
                        "loot {line}"
                    );
                    assert_eq!(
                        gold_before.wrapping_sub(paid).wrapping_add(plunder),
                        w.treasury[usize::from(civ)]
                    );
                    let mode = num(calls.rsplit(':').next().unwrap());
                    if mode == 2 {
                        twice += 1;
                        // The choice marks the city as the thief's own before the dispatcher, so it
                        // counts as recaptured; the dispatcher then records the victim (`+0x0c`).
                        assert_eq!(w.cities[0].original_owner, owner, "{line}");
                        assert_eq!(
                            w.diplomacy[usize::from(owner)][usize::from(civ)] & 0x10,
                            0x10
                        );
                        assert_eq!(out.incident, None, "{line}");
                    } else {
                        assert_eq!(out.incident, Some(owner), "{line}");
                    }
                    if human & (1 << civ) != 0 {
                        human_paid += 1;
                    }
                    assert_eq!(w.cities[0].owner, u16::from(civ), "{line}");
                    // The tiles and the units.
                    let (mut seen, mut seen_sum, mut known, mut known_sum) = (0, 0, 0, 0);
                    let sw = w.map.stored_w;
                    for i in 0..sw * map_height {
                        let (y, x) = (i / sw, 2 * (i % sw) + ((i / sw) & 1));
                        let tile_sum = (x as i64 + 1) * 1009 + y as i64 * 7 + (1i64 << civ);
                        if w.map.visible[i] & (1 << civ) != 0 {
                            seen += 1;
                            seen_sum += tile_sum;
                        }
                        if w.map.known_improvements[usize::from(civ) - 1][i] != 0 {
                            known += 1;
                            known_sum += tile_sum - (1i64 << civ) + i64::from(civ);
                        }
                    }
                    assert_eq!(format!("{seen}:{seen_sum}"), o[17], "reveal {line}");
                    assert_eq!(format!("{known}:{known_sum}"), o[18], "remember {line}");
                    let after = list(o[15], |s| s.to_string());
                    for (k, a) in after.iter().enumerate().skip(1) {
                        let p: Vec<i64> = a.split(':').map(num).collect();
                        let u = &w.units[k];
                        assert_eq!(i64::from(u.owner), p[0], "unit {k} owner {line}");
                        if (before[k].0 != u.owner) && u.id != 0 {
                            assert_eq!(u.home, 0, "unit {k} home {line}");
                            assert_eq!(i64::from(u.orders), p[3], "unit {k} orders {line}");
                            assert_eq!(p[2], 0, "unit {k} spent {line}");
                            let allowance =
                                w.movement_allowance(&rules, usize::from(u.type_id), u.owner, 0);
                            assert_eq!(u.moves_left, allowance, "unit {k} {line}");
                        }
                    }
                }
                Detail::IncitePrevented(why) => {
                    prevented += 1;
                    assert!(!captured, "{line}");
                    assert_eq!(w.treasury[usize::from(civ)], gold_before, "{line}");
                    let box_text = if why == Refusal::Democracy {
                        "box:NOREVOLT"
                    } else {
                        ""
                    };
                    if human & (1 << civ) != 0 && matches!(why, Refusal::Democracy) {
                        assert!(calls.contains(box_text), "{line}");
                    }
                }
                Detail::Declined => {
                    declined += 1;
                    assert!(!captured, "{line}");
                    assert_eq!(w.treasury[usize::from(civ)], gold_before, "{line}");
                }
                _ => {
                    // The computer fell back to Steal Technology (dispatched 6 then 2).
                    fell_back += 1;
                    assert_eq!(dispatched.get(1), Some(&2), "{line}");
                    assert!(!captured, "{line}");
                }
            }
            // The thief's gold, civ word and city former owner.
            assert_eq!(
                i64::from(w.treasury[usize::from(civ)].wrapping_sub(plunder)),
                num(o[12]),
                "gold {line}"
            );
            assert_eq!(
                i64::from(w.ai_state.civ_word_1c[usize::from(civ)]),
                num(o[13]),
                "word {line}"
            );
            if !captured {
                assert_eq!(i64::from(w.cities[0].original_owner), num(o[14]), "{line}");
            }
            assert_eq!(w.units[0].id == 0, escape_deleted || out.used_up, "{line}");
        }
        assert!(ran > 900 && moved > 150, "{ran} {moved}");
        assert!(
            fell_back > 100 && prevented > 100 && declined > 10,
            "{fell_back} {prevented} {declined}"
        );
        assert!(twice > 5 && human_paid > 20, "{twice} {human_paid}");
    }
}
