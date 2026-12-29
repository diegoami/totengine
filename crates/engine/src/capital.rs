//! The first part of the capture dispatcher `0x53c765(city, captor, mode)` (#566): from its first
//! instruction to `0x53d2ee`. It runs before the city changes hands: the treaty bits of a conquest
//! between the two civs, the civil-war test, and — when the city holds the Palace — the search for
//! the victim's new capital and the payment that moves it.
//!
//! Native-verified (`tools/capital_check.py`, `docs/evidence/capital-vectors.txt`, evidence
//! §Capital relocation, 2,000 contexts of the routine from its first instruction), with
//! `0x4545d2`, `0x454500`, `0x53adc6`, `0x43002e`, `0x4300af` and `0x566dad` run unchanged:
//!
//! 1. A mode below 2 starts with MAKEAGGRESSION (`0x53ac50`, [`WorldState::make_aggression`]).
//! 2. When either civ is human (and not, on a difficulty above 1, a civ flagged `0x487ccf`):
//!    `0x4545d2(captor, victim, 0x10000)`; a human captor under government 6 with power rank 7
//!    gives the victim's word `0x400000`; any other human captor does too when the victim ranks
//!    below it and the captor already holds an even number (two or more) of cities whose former
//!    owner is the victim.
//! 3. `0x454500(captor, victim, 0x800)`; a computer victim whose city has size 15 or more, taken
//!    by anyone but its former owner, gets the word `0x10` towards the captor.
//! 4. **Civil war**: a computer victim losing its Palace with more than four cities, when the
//!    captor outranks it (a computer captor: when the first human does), and the test `0x53b99f`
//!    passes, splits ([`WorldState::run_civil_war`]). The loot is worked out after that, from what
//!    the war leaves. A war that finds no free civ makes the central city `0x53b6ba` start a Palace
//!    (`tools/civil_war_capture_check.py`, 2,600 contexts with the war run inside the routine).
//!    The test's first question is the scenario's: a NOSCHISM event ([`crate::no_schism`])
//!    prevents the split. Its actions run at once, before the loot, no Palace is bought, and
//!    the victim's central city starts one too
//!    (`tools/no_schism_capture_check.py`, 1,500 contexts with the original's own event parser).
//! 5. **Palace**: the victim's other cities of size 8 or more, at least half the captured one,
//!    are scored `3 * size - distance + 4 * stack` (`x3/2` with improvement 0x1b, `x2` with
//!    improvement 8 or the wonder 6, `x3` with improvement 0x11, `/2` on another landmass); the
//!    best positive-gold candidate is bought for 1000: a human at the screen is asked, another
//!    human is sent a message and, unanswered, a computer-like rule decides (a flagged civ, 12 or
//!    more cities or twice the price); a computer decides by the same rule from difficulty 3. A
//!    purchase takes the gold, gives the city improvement 1 and tells the owner; otherwise the
//!    owner is told its capital is lost (`0x487d82`).
//!
//! Not ported: the notices and boxes (reported by name), the computer's rebuild
//! `0x434d81`, and the dispatcher after `0x53d2ee`.

use crate::events::EventEngine;
use crate::WorldState;

pub(crate) const PALACE: usize = 1;
const PRICE: i32 = 1000;

/// What the first part reads besides the world.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CaptureContext {
    /// Network game mode `0x607652`.
    pub net_mode: u8,
    /// The civ whose machine runs the game `0x67a6e0`.
    pub active: u8,
    /// A battle is on (`0x6031b8`).
    pub battle: bool,
    /// The civs flagged by `0x487ccf` (bit 2 of the civ flag byte `0x5f739e`).
    pub flag2: u8,
    /// The civs flagged by `0x487cfd` (bit 1).
    pub flag1: u8,
    /// A human's answer to the purchase box.
    pub accept: bool,
    /// The remote human's reply arrives before the time-out.
    pub reply: bool,
    /// What `0x53b99f(victim)` answers: true ends the civil-war test.
    pub no_civil_war: bool,
    /// Run the civil war on the world instead of answering from the two fields below (the
    /// engine's own captures; the native probe's contexts leave it false).
    pub run_civil_war: bool,
    /// What the civil war `0x53b6ba(victim)` returns: a city slot, or negative for none.
    pub civil_result: i32,
    /// Run the treaty-break consequences `0x44af04` MAKEAGGRESSION calls (the native probe
    /// records the call and does not run it; the engine's own captures do).
    pub consequences: bool,
}

/// The facts of the map the search reads (`0x566dad`, `0x5691ed` + `0x56b64b`, `0x5701d1`).
pub struct CapitalTiles<'a> {
    /// The doubled map width and the flat-world flag.
    pub w2: i32,
    pub flat: bool,
    pub stack: &'a dyn Fn(u16, u16) -> i32,
    pub landmass: &'a dyn Fn(u16, u16) -> i32,
}

/// What the part did: the callees it reached that are not ported, in order, as the probe records
/// them (`aggression` is run, the rest are only reported): `civil_war:victim`, `box:CANESCAPE`,
/// `net:0x17`, `net:0x18`, `hard:ESCAPE`, `palace:city:99`, `lost:victim`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Capital {
    pub steps: Vec<String>,
    /// A NOSCHISM event prevented the civil war (`no_schism:victim` in the steps); its actions ran.
    pub prevented: bool,
    /// The loot `0x53adc6`, worked out where the original does (`0x53cc52`): after a NOSCHISM
    /// event's actions or the civil war, from the treasury and the population they leave, and before
    /// the new Palace is paid for.
    pub loot: i32,
    /// Those actions destroyed the captured city (CHANGETERRAIN).
    pub gone: bool,
}

impl WorldState {
    /// The engine's answers for what the world does not hold: a human victim accepts the
    /// purchase of the new Palace, no network game and no flagged civ; the civil war runs.
    pub(crate) fn capture_context(&self, victim: u8) -> CaptureContext {
        let ships = |has: fn(&Self, u8) -> bool| {
            let has = (1..8).filter(|&c| self.computers_have_ships() && has(self, c));
            has.fold(0, |mask, civ| mask | 1 << civ)
        };
        CaptureContext {
            flag1: ships(Self::ship_begun),
            flag2: ships(Self::ship_launched),
            active: victim,
            accept: true,
            no_civil_war: true,
            run_civil_war: true,
            civil_result: -1,
            consequences: true,
            ..Default::default()
        }
    }

    /// The first part of `0x53c765` with the world's own map, in a game without events.
    pub fn capital_phase(
        &mut self,
        rules: &tot_kit::Rules,
        city: usize,
        captor: u8,
        mode: i32,
        ctx: &CaptureContext,
    ) -> Capital {
        self.capital_phase_with_events(rules, None, city, captor, mode, ctx)
    }

    /// [`WorldState::capital_phase`] with the scenario's events: a NOSCHISM event prevents the
    /// civil war, and its actions run where the original runs them (`0x53cc00`), before the loot
    /// and the new Palace.
    pub(crate) fn capital_phase_with_events(
        &mut self,
        rules: &tot_kit::Rules,
        mut events: Option<&mut EventEngine>,
        city: usize,
        captor: u8,
        mode: i32,
        ctx: &CaptureContext,
    ) -> Capital {
        let victim = (self.cities[city].owner & 0xff) as u8;
        let wonder = self.has_active_wonder(rules, victim & 7, 6);
        let w2 = 2 * self.map.stored_w as i32;
        let flat = self.game_flags & 0x8000 != 0;
        let stacks: Vec<((u16, u16), i32)> = self
            .cities
            .iter()
            .map(|c| (c.x, c.y))
            .map(|at| (at, self.tile_stack(at.0, at.1).len() as i32))
            .collect();
        let lands: Vec<((u16, u16), i32)> = self
            .cities
            .iter()
            .map(|c| (c.x, c.y))
            .map(|at| {
                let id = self
                    .map
                    .stored_index(at.0, at.1)
                    .map_or(0, |i| i32::from(self.map.landmass[i]));
                (at, id)
            })
            .collect();
        let lookup = |table: Vec<((u16, u16), i32)>| {
            move |x: u16, y: u16| {
                table
                    .iter()
                    .find(|(at, _)| *at == (x, y))
                    .map_or(0, |(_, v)| *v)
            }
        };
        let (stack, landmass) = (lookup(stacks), lookup(lands));
        let tiles = CapitalTiles {
            w2,
            flat,
            stack: &stack,
            landmass: &landmass,
        };
        if mode < 2 {
            self.make_aggression_with(ctx.consequences.then_some(rules), captor, victim);
        }
        let alive = self.ai_state.alive_mask;
        let part = self.capital_part_asking(&tiles, wonder, city, captor, ctx, &mut |w, victim| {
            events
                .as_deref_mut()
                .is_some_and(|e| w.schism_prevented(rules, e, victim))
                // `0x53b9af`, after the scenario's events have let it be.
                || !w.scripts_allow(crate::scripts::Hook::Schism(victim))
        });
        if part.prevented {
            return part;
        }
        // A civil war's new civ takes its tribe's name, in a game with tribes (#567).
        let born = self.ai_state.alive_mask & !alive;
        for civ in (1..8u8).filter(|c| born >> c & 1 != 0) {
            crate::tribes::name_new_civ(self, rules, civ);
        }
        part
    }

    /// The first part of `0x53c765` after its MAKEAGGRESSION, with the map facts given.
    pub fn capital_part(
        &mut self,
        tiles: &CapitalTiles,
        wonder: bool,
        city: usize,
        captor: u8,
        ctx: &CaptureContext,
    ) -> Capital {
        self.capital_part_asking(tiles, wonder, city, captor, ctx, &mut |_, _| false)
    }

    /// [`WorldState::capital_part`], where `ask` is the civil war's gate `0x4d38ef`: true when a
    /// NOSCHISM event prevents the war of the civ it is given.
    fn capital_part_asking(
        &mut self,
        tiles: &CapitalTiles,
        wonder: bool,
        city: usize,
        captor: u8,
        ctx: &CaptureContext,
        ask: &mut dyn FnMut(&mut Self, u8) -> bool,
    ) -> Capital {
        let mut out = Capital::default();
        let victim = (self.cities[city].owner & 0xff) as u8;
        let (v, k) = (usize::from(victim), usize::from(captor));
        let humans = self.human_mask;
        let human = |civ: u8| humans & (1 << (civ & 7)) != 0;
        let recapture = self.cities[city].original_owner == captor;
        let flagged = |civ: u8| ctx.flag2 & (1 << (civ & 7)) != 0;
        let rank = |s: &Self, civ: usize| s.ai_state.power_ranks[civ];
        if (human(captor) || human(victim))
            && !((flagged(victim) || flagged(captor)) && self.difficulty > 1)
        {
            self.treaty_set(captor, victim, 0x10000);
            if human(captor) {
                if self.governments[k] == 6 && rank(self, k) == 7 {
                    self.diplomacy[v][k] |= 0x400000;
                } else if rank(self, v) < rank(self, k) {
                    let held = self
                        .cities
                        .iter()
                        .enumerate()
                        .filter(|(i, c)| {
                            c.city_id != 0
                                && c.map_id == 0
                                && *i != city
                                && c.original_owner == victim
                                && (c.owner & 0xff) as u8 == captor
                        })
                        .count();
                    if held >= 2 && held & 1 == 0 {
                        self.diplomacy[v][k] |= 0x400000;
                    }
                }
            }
        }
        self.treaty_clear(captor, victim, 0x800);
        if !human(victim) && self.cities[city].size >= 15 && !recapture {
            self.diplomacy[v][k] |= 0x10;
        }
        let mut civil = -1;
        if !human(victim) && self.cities[city].has_building(PALACE) && self.city_counts[v] > 4 {
            let outranks = if human(captor) {
                rank(self, v) > rank(self, k)
            } else {
                let first = usize::from(self.ai_state.power_reference).min(7);
                rank(self, first) < rank(self, v)
            };
            if outranks && ask(self, victim) {
                out.steps.push(format!("no_schism:{victim}"));
                out.prevented = true;
                if self.cities.get(city).is_none_or(|c| c.city_id == 0) {
                    out.gone = true;
                    return out;
                }
                civil = self.central_city_but(victim, city);
            } else if outranks && ctx.run_civil_war {
                // The war on the world (`WorldState::run_civil_war`): an answer of 1 goes on, 0 (no
                // free civ) takes the victim's central city, as after a prevented war.
                out.steps.push(format!("civil_war:{victim}"));
                if !self.run_civil_war(victim) {
                    civil = self.central_city_but(victim, city);
                }
            } else if outranks && !ctx.no_civil_war {
                out.steps.push(format!("civil_war:{victim}"));
                civil = ctx.civil_result;
            }
        }
        out.loot = crate::capture::loot(
            self.cities[city].size,
            self.treasury[v],
            self.ai_state.population[v],
        );
        if !self.cities[city].has_building(PALACE) {
            return out;
        }
        let (cx, cy) = (self.cities[city].x, self.cities[city].y);
        let city_size = self.cities[city].size as i32;
        let mut best = -999;
        let mut best_city: Option<usize> = None;
        for j in 0..self.cities.len() {
            let c = &self.cities[j];
            if c.city_id == 0
                || c.map_id != 0
                || !crate::several_maps::same_map(c.y, cy)
                || (c.owner & 0xff) as u8 != victim
                || j == city
                || city_size / 2 > c.size as i32
                || (c.size as i32) < 8
            {
                continue;
            }
            let mut score = c.size as i32 * 3
                - crate::placement::diamond_distance(
                    tiles.w2,
                    tiles.flat,
                    i32::from(c.x),
                    i32::from(c.y),
                    i32::from(cx),
                    i32::from(cy),
                );
            score += 4 * (tiles.stack)(c.x, c.y);
            if c.has_building(0x1b) {
                score = score * 3 / 2;
            }
            if c.has_building(8) || wonder {
                score <<= 1;
            }
            if c.has_building(0x11) {
                score *= 3;
            }
            if (tiles.landmass)(c.x, c.y) != (tiles.landmass)(cx, cy) {
                score /= 2;
            }
            if best < score {
                best = score;
                best_city = Some(j);
            }
        }
        let mut decision = false;
        // `0x5691ed`-style slot 0 is never taken: the search starts from "none" = -1 and asks > 0.
        if self.treasury[v] >= PRICE && best_city.is_some_and(|j| j > 0) && civil < 0 {
            let best_city = best_city.unwrap_or(0);
            let others = |s: &Self| {
                flagged_1(ctx, victim) || s.city_counts[v] >= 12 || s.treasury[v] >= 2 * PRICE
            };
            if human(victim) && ctx.active == victim && !ctx.battle {
                out.steps.push("box:CANESCAPE".into());
                decision = ctx.accept;
            } else if human(victim) && self.net_mode_at_least_three(ctx) && !ctx.battle {
                out.steps.push("net:0x17".into());
                if !ctx.reply {
                    decision = others(self);
                }
            } else if self.difficulty >= 3 {
                decision = others(self);
            }
            if decision {
                self.treasury[v] -= PRICE;
                self.cities[best_city].buildings[PALACE / 8] |= 1 << (PALACE % 8);
                if human(victim) && ctx.net_mode >= 3 && ctx.active != victim {
                    out.steps.push("net:0x18".into());
                } else {
                    out.steps.push("hard:ESCAPE".into());
                }
                if !human(victim) {
                    out.steps.push(format!("palace:{best_city}:99"));
                }
                return out;
            }
        }
        out.steps.push(format!("lost:{victim}"));
        self.ship_falls_with_the_capital(victim);
        if civil >= 0 {
            // `0x53d2e6`: the central city's production byte `+0x3b` becomes -1, a Palace, after a
            // prevented war and after one that found no free civ.
            out.steps.push(format!("mark:{civil}"));
            let city = civil as usize;
            let old = std::mem::replace(&mut self.cities[city].building, -(PALACE as i8));
            self.track_production_change(city, old);
        }
        out
    }

    /// `0x53cc1d`: the civ's central city, with the captured one out of its hands for the search;
    /// negative for none.
    fn central_city_but(&mut self, civ: u8, captured: usize) -> i32 {
        let map = crate::several_maps::map_of(self.cities[captured].y);
        let owner = std::mem::replace(&mut self.cities[captured].owner, 0xff);
        let central = self.central_city_on(civ, map).map_or(-1, |c| c as i32);
        self.cities[captured].owner = owner;
        central
    }

    fn net_mode_at_least_three(&self, ctx: &CaptureContext) -> bool {
        ctx.net_mode >= 3
    }
}

fn flagged_1(ctx: &CaptureContext, civ: u8) -> bool {
    ctx.flag1 & (1 << (civ & 7)) != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{BTreeMap, BTreeSet};

    const VECTORS: &str = include_str!("../../../docs/evidence/capital-vectors.txt");

    fn hex(t: &str) -> u64 {
        u64::from_str_radix(t, 16).unwrap()
    }

    fn nums(t: &str) -> Vec<i64> {
        t.split('+').map(|n| n.parse().unwrap()).collect()
    }

    /// The 2,000 contexts of the native routine up to `0x53d2ee`.
    /// A capture (the dispatcher's mode 0) ends the treaty through MAKEAGGRESSION, whose
    /// consequences `0x44af04` run for a human party unless the native probe's replay (which
    /// only records the call) turns them off.
    #[test]
    fn a_human_capture_runs_the_treaty_break_consequences() {
        let mut base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = crate::air::tests::rules();
        base.cities[0].owner = 2;
        base.cities[0].original_owner = 2;
        base.human_mask = 1 << 1;
        base.difficulty = 2;
        base.diplomacy[1][2] = 0x5;
        base.diplomacy[2][1] = 0x5;
        assert!(base.capture_context(2).consequences);
        let run = |consequences: bool| {
            let mut w = base.clone();
            let ctx = CaptureContext {
                consequences,
                ..w.capture_context(2)
            };
            w.capital_phase(&rules, 0, 1, 0, &ctx);
            w
        };
        let (with, without) = (run(true), run(false));
        assert_ne!(with.ai_state.reputation, without.ai_state.reputation);
        assert_eq!(with.diplomacy[1][2] & 0x2000, 0x2000, "war");
        assert_eq!(without.diplomacy[1][2] & 0x6, 0, "the treaty ended");
        let mut reference = base.clone();
        reference.treaty_set(1, 2, 0x0); // no-op: the helper's own call below
        reference.treaty_clear(1, 2, 0x60);
        reference.treaty_break_with_cascade(&rules, 1, 2, -1);
        assert_eq!(with.ai_state.reputation, reference.ai_state.reputation);
    }

    #[test]
    fn native_capital_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut cases, mut seen) = (0, BTreeSet::new());
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let (captor, victim): (u8, u8) = (f[0].parse().unwrap(), f[1].parse().unwrap());
            let mode: u8 = f[2].parse().unwrap();
            let (v, k) = (usize::from(victim), usize::from(captor));
            let mut w = base.clone();
            w.human_mask = f[3].parse::<u32>().unwrap() as u8;
            w.difficulty = f[6].parse().unwrap();
            for (civ, r) in nums(f[7]).iter().enumerate() {
                w.ai_state.power_ranks[civ] = *r as u8;
            }
            w.ai_state.power_reference = f[8].parse().unwrap();
            for (civ, n) in nums(f[9]).iter().enumerate() {
                w.city_counts[civ] = *n as i16;
            }
            for (civ, g) in nums(f[10]).iter().enumerate() {
                w.governments[civ] = *g as u8;
            }
            for (civ, g) in nums(f[11]).iter().enumerate() {
                w.treasury[civ] = *g as i32;
            }
            for (i, word) in f[12].split(',').enumerate() {
                w.diplomacy[i / 8][i % 8] = hex(word) as u32;
            }
            let template = w.cities[0].clone();
            w.cities.clear();
            let (mut stacks, mut lands) = (BTreeMap::new(), BTreeMap::new());
            for (i, c) in f[13].split('+').enumerate() {
                let p: Vec<&str> = c.split(':').collect();
                let mut city = template.clone();
                city.x = p[0].parse().unwrap();
                city.y = p[1].parse().unwrap();
                city.owner = p[2].parse().unwrap();
                city.size = p[3].parse().unwrap();
                city.original_owner = p[4].parse().unwrap();
                city.buildings = std::array::from_fn(|b| (hex(p[5]) >> (8 * b)) as u8);
                city.flags = p[6].parse().unwrap();
                (city.map_id, city.city_id) = (0, 1000 + i as u32);
                stacks.insert((city.x, city.y), p[8].parse::<i32>().unwrap());
                lands.insert((city.x, city.y), p[7].parse::<i32>().unwrap());
                w.cities.push(city);
            }
            let target: usize = f[14].parse().unwrap();
            let mask = |t: &str| {
                nums(t)
                    .iter()
                    .enumerate()
                    .fold(0u8, |m, (i, x)| if *x != 0 { m | 1 << i } else { m })
            };
            let ctx = CaptureContext {
                net_mode: f[5].parse().unwrap(),
                active: f[4].parse().unwrap(),
                battle: false,
                flag2: mask(f[18]),
                flag1: mask(f[19]),
                accept: f[20] == "1",
                reply: f[21].parse::<i32>().unwrap() >= 0,
                no_civil_war: f[16] != "0",
                run_civil_war: false,
                civil_result: f[17].parse().unwrap(),
                consequences: false,
            };
            let tiles = CapitalTiles {
                w2: f[22].parse().unwrap(),
                flat: f[23] == "1",
                stack: &|x, y| stacks[&(x, y)],
                landmass: &|x, y| lands[&(x, y)],
            };
            let got = w.capital_part(&tiles, f[15] == "1", target, captor, &ctx);
            let o: Vec<&str> = output.split(' ').collect();
            assert_eq!(o[0], "5493486", "{line}");
            let words = o[1].split('+').map(hex).collect::<Vec<_>>();
            let rows = [
                w.diplomacy[v][v],
                w.diplomacy[v][k],
                w.diplomacy[k][v],
                w.diplomacy[k][k],
            ];
            assert_eq!(
                words,
                rows.iter().map(|&x| u64::from(x)).collect::<Vec<_>>(),
                "{line}"
            );
            assert_eq!(
                nums(o[2]),
                [i64::from(w.treasury[v]), i64::from(w.treasury[k])],
                "{line}"
            );
            let held: Vec<String> = w
                .cities
                .iter()
                .map(|c| {
                    let b = c
                        .buildings
                        .iter()
                        .rev()
                        .fold(0u64, |a, &x| a << 8 | u64::from(x));
                    format!("{}:{b:x}", c.owner)
                })
                .collect();
            assert_eq!(o[3], held.join("+"), "{line}");
            // The native calls the part reaches that the world does not hold.
            let native: Vec<&str> = o[4]
                .split('+')
                .filter(|s| {
                    !(s.starts_with("text:")
                        || s.starts_with("number:")
                        || s.starts_with("aggression:")
                        || *s == "-")
                })
                .collect();
            assert_eq!(
                native,
                got.steps.iter().map(String::as_str).collect::<Vec<_>>(),
                "{line}"
            );
            assert_eq!(o[4].contains("aggression:"), mode < 2, "{line}");
            for s in &got.steps {
                seen.insert(s.split(':').next().unwrap().to_string());
            }
            cases += 1;
        }
        assert_eq!(cases, 2000);
        for key in ["civil_war", "box", "net", "hard", "palace", "lost", "mark"] {
            assert!(seen.contains(key), "{key} never reached: {seen:?}");
        }
    }

    /// `tools/no_schism_capture_check.py`: 1,500 native captures with a scenario's events loaded.
    /// The gate is asked in the same captures, its events run before the loot is worked out, no
    /// Palace is bought after a prevented war, and the central city starts one.
    #[test]
    fn native_no_schism_capture_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let rules = crate::air::tests::rules();
        let names = [
            "Reds",
            "Blues",
            "Greens",
            "Old Golds",
            "Whites",
            "Blacks",
            "Greys",
        ];
        let ints = |t: &str| -> Vec<i64> {
            t.split(',')
                .filter(|v| *v != "-")
                .map(|v| v.parse().unwrap())
                .collect()
        };
        let (mut asked, mut prevented, mut marked) = (0, 0, 0);
        for line in include_str!("../../../docs/evidence/no-schism-capture-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let part: Vec<&str> = line.split('\t').collect();
            let f: Vec<&str> = part[1].split(' ').collect();
            let o: Vec<&str> = part[2].split(' ').collect();
            let (captor, mode): (u8, i32) = (f[0].parse().unwrap(), f[2].parse().unwrap());
            let victim: usize = f[1].parse().unwrap();
            let mut w = base.clone();
            (w.map.stored_w, w.map.stored_h) = (20, 30);
            w.map.landmass = vec![1; 600];
            w.human_mask = f[3].parse().unwrap();
            w.difficulty = f[4].parse().unwrap();
            w.ai_state.power_reference = f[5].parse().unwrap();
            w.ai_state.power_ranks = std::array::from_fn(|c| ints(f[6])[c] as u8);
            w.city_counts = std::array::from_fn(|c| ints(f[7])[c] as i16);
            w.ai_state.population = std::array::from_fn(|c| ints(f[8])[c] as i16);
            w.treasury = std::array::from_fn(|c| ints(f[9])[c] as i32);
            w.diplomacy = [[0; 8]; 8];
            let civ = w.civs[0].clone();
            w.civs = (1..8u8)
                .map(|id| crate::Civ {
                    id,
                    plural: names[usize::from(id) - 1].into(),
                    ..civ.clone()
                })
                .collect();
            let template = w.cities[0].clone();
            w.cities = f[10]
                .split('+')
                .enumerate()
                .map(|(i, c)| {
                    let c = ints(c);
                    let mut city = template.clone();
                    (city.x, city.y, city.map_id) = (c[0] as u16, c[1] as u16, 0);
                    (city.owner, city.original_owner) = (c[2] as u16, c[2] as u8);
                    (city.size, city.city_id) = (c[3] as u16, i as u32 + 1);
                    city.buildings = [(c[4] as u8) << PALACE, 0, 0, 0, 0];
                    city.building = 0;
                    city
                })
                .collect();
            // Every civ lives, as in the probe (`0x60765a` = 0xfe): a unit each, away from the cities.
            let unit = w.units[0].clone();
            w.units = (1..8u8)
                .map(|owner| {
                    let mut u = unit.clone();
                    (u.id, u.owner, u.x, u.y) = (u32::from(owner), owner, 0, 29);
                    u
                })
                .collect();
            let target: usize = f[11].parse().unwrap();
            let ctx = CaptureContext {
                // What the probe answers for a war that goes on; no box for a human victim.
                run_civil_war: false,
                no_civil_war: true,
                consequences: false,
                active: captor,
                ..w.capture_context(victim as u8)
            };
            let text = part[0].replace('|', "\n");
            let mut events = EventEngine::new(tot_kit::parse_events(&text).unwrap());
            let out =
                w.capital_phase_with_events(&rules, Some(&mut events), target, captor, mode, &ctx);
            let steps: Vec<&str> = o[0].split(',').collect();
            assert_eq!(out.prevented, steps.contains(&"event"), "{line}");
            asked += usize::from(out.prevented || steps.contains(&"war"));
            prevented += usize::from(out.prevented);
            assert_eq!(i64::from(out.loot), o[1].parse::<i64>().unwrap(), "{line}");
            assert_eq!(w.treasury.map(i64::from).to_vec(), ints(o[2]), "{line}");
            let palaces: Vec<i64> = w
                .cities
                .iter()
                .map(|c| i64::from(c.has_building(PALACE)))
                .collect();
            assert_eq!(palaces, ints(o[3]), "{line}");
            let marks: Vec<i64> = (0..w.cities.len())
                .filter(|&i| w.cities[i].building == -1)
                .map(|i| i as i64)
                .collect();
            assert_eq!(marks, ints(o[4]), "{line}");
            marked += marks.len();
        }
        assert_eq!((asked, prevented, marked), (590, 353, 346));
    }

    /// A prevented war and one without a free civ (an answer of 0 both) mark the central city.
    #[test]
    fn a_war_without_room_marks_the_city_as_a_no_schism_event_does() {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let template = w.cities[0].clone();
        w.cities = (0..2)
            .map(|i| {
                let mut c = template.clone();
                (c.city_id, c.map_id, c.owner, c.original_owner) = (i + 1, 0, 2, 2);
                (c.x, c.y, c.size, c.building) = (2 * i as u16, 0, 9, 1);
                c.buildings = [u8::from(i == 0) << PALACE, 0, 0, 0, 0];
                c
            })
            .collect();
        w.human_mask = 2;
        w.city_counts[2] = 5;
        w.ai_state.power_ranks = [0, 1, 7, 3, 4, 5, 6, 0];
        let tiles = CapitalTiles {
            w2: 8,
            flat: false,
            stack: &|_, _| 0,
            landmass: &|_, _| 1,
        };
        for prevented in [false, true] {
            let mut w = w.clone();
            let ctx = CaptureContext {
                civil_result: 1,
                ..Default::default()
            };
            let ask = &mut |_: &mut WorldState, _| prevented;
            let out = w.capital_part_asking(&tiles, false, 0, 1, &ctx, ask);
            assert_eq!(out.steps.last().map(String::as_str), Some("mark:1"));
            assert_eq!(w.cities[1].building, -1);
            assert_eq!(
                w.cities[0].owner, 2,
                "the captured city's owner is put back"
            );
        }
    }
}
