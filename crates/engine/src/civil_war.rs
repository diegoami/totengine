//! The civil war (#566): `0x53b99f(victim)` and its two helpers, the central-city search
//! `0x53b6ba` and the city transfer `0x53b87a`, ported from the unpatched `civ2.bak`
//! (`tools/central_city_check.py`, 2,000 native contexts, evidence §Central city and city
//! transfer; `tools/civil_war_check.py`, 2,000 native contexts, evidence §Civil war).
//!
//! A civ that loses its Palace splits in two. The war takes the highest free civ slot (both its
//! unit word `0x5f690e` and city word `0x5f6910` zero), tallies the victim's city sizes per
//! landmass, finds the Palace city, creates the new civ (`0x488499`, slice A of
//! [`crate::new_civ`], recorded here as `newciv:civ`), halves the victim's treasury and word
//! `0x5f6916` into it, copies the government, the rates and 13 record bytes, stamps the turns, sets
//! the treaty words (`0x2001` and `0x82801`), shows the new civ every tile the victim sees, hands
//! over the cities of the smaller landmasses (or, when the landmasses do not split the civ,
//! the cities farthest from the capital until three times their size reaches the victim's
//! population word), changes the owner of the victim's units that stand on, or have as their home,
//! a city of the war, and puts a Palace back in the most central city of each civ.
//!
//! Like [`crate::unit_create`] the war is a memory-write list ([`War::writes`], every byte the
//! routine writes with its final value) plus the callees not ported, recorded as strings
//! (`gate:`, `newciv:`, `name:`, `text:`, `box:`, `known:`, `claim:`, `sweep-start`, `reveal:`,
//! `sweep-end`, `palace:`, `refresh:`). The gate `0x4d38ef` and the civ creation answer from the
//! case. The network branches (`[0x607652] >= 3`) are not run.

use crate::site::SiteMap;
use std::collections::BTreeMap;

use crate::WorldState;

/// The start of the best sum in `0x53b6ba` (`0x7fff`): a civ whose every city is that far from
/// the rest has no central city.
const NO_CITY_SUM: i32 = 0x7fff;

impl WorldState {
    /// `0x53b6ba(civ)`: the slot of the civ's city on the surface map with the smallest summed
    /// distance (`0x566dad`) to all the civ's cities (itself counts 0), the lower slot on a tie;
    /// `None` when the civ has no city or every sum reaches `0x7fff`.
    pub fn central_city(&self, civ: u8) -> Option<usize> {
        self.central_city_on(civ, 0)
    }

    /// The same on the current map `0x6762f8`, which is that of what is going on.
    pub(crate) fn central_city_on(&self, civ: u8, map: usize) -> Option<usize> {
        let ours: Vec<usize> = self
            .cities
            .iter()
            .enumerate()
            .filter(|(_, c)| c.city_id != 0 && c.map_id == 0 && c.owner as u8 == civ)
            .filter(|(_, c)| crate::several_maps::map_of(c.y) == map)
            .map(|(i, _)| i)
            .collect();
        let mut best = (NO_CITY_SUM, None);
        for &i in &ours {
            let total: i32 = ours
                .iter()
                .map(|&j| {
                    crate::placement::diamond_distance(
                        2 * self.map.stored_w as i32,
                        self.game_flags & 0x8000 != 0,
                        i32::from(self.cities[i].x),
                        i32::from(self.cities[i].y),
                        i32::from(self.cities[j].x),
                        i32::from(self.cities[j].y),
                    )
                })
                .sum();
            if total < best.0 {
                best = (total, Some(i));
            }
        }
        best.1
    }

    /// `0x53b87a(city, from, to)`: the city changes owner with the civs' city counts
    /// (`0x5f6910`) and population words (`0x5f6914`, by the city's size byte read signed). The
    /// original then refreshes the tile claims (`0x57145c(x, y, to, 1, map)`), reported as
    /// `claim:x:y:to:1:0`. Nothing checks that `city` belongs to `from`.
    pub fn transfer_city_counts(&mut self, city: usize, from: u8, to: u8) -> String {
        let (f, t) = (usize::from(from & 7), usize::from(to & 7));
        let size = i16::from(self.cities[city].size as u8 as i8);
        let old_owner = (self.cities[city].owner & 15) as u8;
        let item = self.cities[city].building;
        self.city_counts[f] = self.city_counts[f].wrapping_sub(1);
        self.city_counts[t] = self.city_counts[t].wrapping_add(1);
        self.ai_state.population[f] = self.ai_state.population[f].wrapping_sub(size);
        self.ai_state.population[t] = size.wrapping_add(self.ai_state.population[t]);
        self.cities[city].owner = u16::from(to);
        if old_owner != to && self.cities[city].city_id != 0 {
            self.transfer_production_queue(city, old_owner, item);
        }
        let c = &self.cities[city];
        format!("claim:{}:{}:{to}:1:0", c.x, c.y)
    }
}

const CIV: u32 = 3348;
#[cfg(test)]
const CITIES: u32 = 0x5fd150;
#[cfg(test)]
const CITY: u32 = 92;
#[cfg(test)]
const UNITS: u32 = 0x607c58;
#[cfg(test)]
const UNIT: u32 = 40;

/// A city as the war reads it: the position, the owner byte `+0xa`, the size byte `+0xb` (signed),
/// the record's live dword `+0x56` and the Palace (improvement 1, `0x43002e`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarCity {
    pub x: i32,
    pub y: i32,
    pub map: i32,
    pub owner: i8,
    pub size: u8,
    pub live: bool,
    pub palace: bool,
}

/// A unit as the war reads it: the position, the owner byte `+9`, the home city byte `+0x12`
/// (255 for none, here [`crate::NO_HOME`]), the live dword `+0x1e` and the stack links (previous `+0x1a`, next `+0x1c`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WarUnit {
    pub x: i32,
    pub y: i32,
    pub map: i32,
    pub owner: i8,
    pub home: u16,
    pub live: bool,
    pub prev: i16,
    pub next: i16,
}

/// Everything the war reads outside the tile map (which [`SiteMap`] supplies).
#[derive(Debug, Clone)]
pub struct WarInputs {
    pub victim: usize,
    /// The turn word `0x607648`, the alive byte `0x60765a`, the screen's civ `0x67a6e0`.
    pub turn: i16,
    pub alive: u8,
    pub current: i32,
    /// The answers of the gate `0x4d38ef` and of the civ creation `0x488499`.
    pub gate: bool,
    pub new_ok: bool,
    /// Per civ: the words `0x5f690e`, `0x5f6910` (cities) and `0x5f6914` (population).
    pub unit_words: [i16; 8],
    pub city_counts: [i16; 8],
    pub pops: [i16; 8],
    /// The victim's treasury `0x5f68aa`, word `0x5f6916`, government byte `0x5f68bd`, rates word
    /// `0x5f68b0`, byte `0x5f68b8`, the 13 bytes from `0x5f6900` and capital column `0x5f68b4`.
    pub gold: i32,
    pub word_6916: u16,
    pub government: u8,
    pub rates: u16,
    pub byte_68b8: u8,
    pub block: tot_kit::KnownAdvances,
    pub capital_x: i16,
    /// The tile count word `0x6705a4`.
    pub tiles: i32,
    pub cities: Vec<WarCity>,
    pub units: Vec<WarUnit>,
}

/// The war's effects: the answer (1 = a war happened), every byte written (final values) and
/// the callees not ported.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct War {
    pub answer: i32,
    /// The original's globals, by address.
    pub writes: BTreeMap<u32, u8>,
    /// The new owner of each city, and of each unit with its new home, by number: with many cities (ToTPP) the
    /// original's addresses of cities would run into those of its globals and units.
    pub cities: BTreeMap<usize, u8>,
    pub units: BTreeMap<usize, (u8, Option<u16>)>,
    pub calls: Vec<String>,
}

#[derive(Default)]
struct Out {
    globals: BTreeMap<u32, u8>,
    cities: BTreeMap<usize, u8>,
    units: BTreeMap<usize, (u8, Option<u16>)>,
}

impl Out {
    fn bytes(&mut self, address: u32, v: &[u8]) {
        for (k, b) in v.iter().enumerate() {
            self.globals.insert(address + k as u32, *b);
        }
    }
}

struct Shared {
    cities: Vec<WarCity>,
    counts: [i16; 8],
    pops: [i16; 8],
}

/// `0x53b87a(city, from, to)`: the counts and population words follow the size byte, the owner byte
/// changes, and the tile claims are refreshed (`claim:x:y:to:1:0`).
fn hand_over(st: &mut Shared, o: &mut Out, calls: &mut Vec<String>, k: usize, f: usize, t: usize) {
    let size = i16::from(st.cities[k].size as i8);
    st.counts[f] = st.counts[f].wrapping_sub(1);
    st.counts[t] = st.counts[t].wrapping_add(1);
    st.pops[f] = st.pops[f].wrapping_sub(size);
    st.pops[t] = size.wrapping_add(st.pops[t]);
    st.cities[k].owner = t as i8;
    for civ in [f, t] {
        o.bytes(0x5f6910 + civ as u32 * CIV, &st.counts[civ].to_le_bytes());
        o.bytes(0x5f6914 + civ as u32 * CIV, &st.pops[civ].to_le_bytes());
    }
    o.cities.insert(k, t as u8);
    calls.push(format!(
        "claim:{}:{}:{t}:1:0",
        st.cities[k].x, st.cities[k].y
    ));
}

/// `0x53b6ba(civ)` over the war's own city list: the slot of the civ's city on the current map with
/// the smallest summed distance to its cities, the lower slot on a tie.
fn central_of(cities: &[WarCity], civ: i32, on: &SiteMap) -> Option<usize> {
    let (width, flat, map) = (on.width, on.flat, on.active as i32);
    let ours: Vec<usize> = (0..cities.len())
        .filter(|&i| cities[i].live && cities[i].map == map && i32::from(cities[i].owner) == civ)
        .collect();
    let mut best = (NO_CITY_SUM, None);
    for &i in &ours {
        let total: i32 = ours
            .iter()
            .map(|&j| {
                crate::placement::diamond_distance(
                    width,
                    flat,
                    cities[i].x,
                    cities[i].y,
                    cities[j].x,
                    cities[j].y,
                )
            })
            .sum();
        if total < best.0 {
            best = (total, Some(i));
        }
    }
    best.1
}

/// `0x53b99f(victim)` for a game that is not networked, on the surface map (`map.active`).
pub fn civil_war(i: &WarInputs, map: &SiteMap) -> War {
    let mut o = Out::default();
    let mut calls = vec![format!("gate:{}", i.victim)];
    let v = i.victim as i32;
    let active = map.active as i32;
    let done = |o: Out, calls: Vec<String>, answer| War {
        answer,
        writes: o.globals,
        cities: o.cities,
        units: o.units,
        calls,
    };
    if !i.gate {
        return done(o, calls, 0);
    }
    let mut new = -1;
    for c in 1..8 {
        if i.unit_words[c] == 0 && i.city_counts[c] == 0 {
            new = c as i32;
        }
    }
    if new <= 0 {
        return done(o, calls, 0);
    }
    let mut st = Shared {
        cities: i.cities.clone(),
        counts: i.city_counts,
        pops: i.pops,
    };
    // The tally of the victim's city sizes per landmass and its Palace city.
    let mut tally = [0i32; 256];
    let (mut cap_lm, mut cap_x, mut cap_y, mut cap_city) = (-1i32, 0i32, 0i32, 0usize);
    for (k, c) in st.cities.iter().enumerate() {
        if !c.live || c.map != active || i32::from(c.owner) != v {
            continue;
        }
        let lm = map.landmass(c.x, c.y, map.active);
        tally[lm] += i32::from(c.size as i8);
        if !c.palace {
            continue;
        }
        if cap_lm < 0 || i32::from(i.capital_x) == c.x {
            (cap_lm, cap_x, cap_y, cap_city) = (lm as i32, c.x, c.y, k);
        }
    }
    if cap_lm < 0 {
        return done(o, calls, 0);
    }
    let bit = 1u8 << new;
    o.globals.insert(0x60765a, i.alive & !bit);
    calls.push(format!("newciv:{new}"));
    if !i.new_ok {
        return done(o, calls, 0);
    }
    o.globals.insert(0x60765a, (i.alive & !bit) | bit);
    calls.push(format!("name:{v}"));
    calls.push(format!("text:0:{v}"));
    calls.push(format!("name:{new}"));
    calls.push(format!("text:1:{new}"));
    calls.push("box:5dc9ec".to_string());
    let (vc, nc) = (v as u32 * CIV, new as u32 * CIV);
    let half = i.gold / 2;
    o.bytes(0x5f68aa + nc, &half.to_le_bytes());
    o.bytes(0x5f68aa + vc, &i.gold.wrapping_sub(half).to_le_bytes());
    o.bytes(0x5f6916 + nc, &(i.word_6916 >> 1).to_le_bytes());
    o.bytes(0x5f68bd + nc, &[i.government]);
    o.bytes(0x5f68b0 + nc, &i.rates.to_le_bytes());
    o.bytes(0x5f68b8 + nc, &[i.byte_68b8]);
    o.bytes(0x5f6900 + nc, &i.block[..13]);
    for k in 1..8u32 {
        let stamp = (i32::from(i.turn) - 8) as u16;
        o.bytes(0x5f7380 + k * CIV + new as u32 * 2, &stamp.to_le_bytes());
    }
    o.bytes(0x5f68c8 + nc + v as u32 * 4, &0x2001u32.to_le_bytes());
    o.bytes(0x5f68c8 + vc + new as u32 * 4, &0x82801u32.to_le_bytes());
    // Every tile the victim sees is shown to the new civ.
    calls.push("sweep-start".to_string());
    let (mut x, mut y) = (0i32, 0i32);
    for _ in 0..i.tiles {
        if map.record(x, y, map.active)[4] & (1u8 << v) != 0 {
            calls.push(format!("reveal:{x}:{y}:{}:1:1:{active}", bit));
        }
        x += 2;
        if map.width <= x {
            y += 1;
            x = y & 1;
        }
    }
    calls.push("sweep-end".to_string());
    // The landmasses: those that stay (1) and those that rebel (2).
    let mut best = tally[cap_lm as usize];
    let mut other = 0i32;
    for k in 0..256usize {
        if tally[k] == 0 {
            continue;
        }
        if other > best || cap_lm as usize == k {
            if cap_lm as usize != k {
                best += tally[k];
            }
            tally[k] = 1;
        } else {
            other += tally[k];
            tally[k] = 2;
        }
    }
    if 2 * other > best && other <= best {
        for k in 0..st.cities.len() {
            let c = st.cities[k];
            if !c.live || c.map != active || i32::from(c.owner) != v {
                continue;
            }
            let lm = map.landmass(c.x, c.y, map.active);
            if tally[lm] != 2 {
                calls.push(format!("known:{k}:{new}"));
            } else {
                calls.push(format!("known:{k}:{v}"));
                hand_over(&mut st, &mut o, &mut calls, k, v as usize, new as usize);
            }
        }
    } else {
        // The population word is read once, before the first round.
        let pop = i32::from(st.pops[v as usize]);
        let mut moved = 0i32;
        while 3 * moved < pop {
            let (mut max, mut pick) = (1i32, -1i32);
            for k in 0..st.cities.len() {
                let c = st.cities[k];
                if !c.live || c.map != active || i32::from(c.owner) != v {
                    continue;
                }
                calls.push(format!("known:{k}:{new}"));
                calls.push(format!("known:{k}:{v}"));
                let d =
                    crate::placement::diamond_distance(map.width, map.flat, cap_x, cap_y, c.x, c.y);
                if d > max {
                    (max, pick) = (d, k as i32);
                }
            }
            if pick < 0 {
                break;
            }
            moved += i32::from(st.cities[pick as usize].size as i8);
            hand_over(
                &mut st,
                &mut o,
                &mut calls,
                pick as usize,
                v as usize,
                new as usize,
            );
        }
    }
    // The units: those of the victim on a city of the war, or with one as their home, follow it.
    let mut units = i.units.clone();
    for slot in 0..units.len() {
        let u = units[slot];
        if !u.live || u.map != active || i32::from(u.owner) != v {
            continue;
        }
        // `0x42fe9b`: the live city on the unit's tile (a city tile with an owner).
        let mut c = -1i32;
        if map.inside(u.x, u.y) && map.city_owner(u.x, u.y, u.map as usize) >= 0 {
            c = st
                .cities
                .iter()
                .position(|k| k.live && k.x == u.x && k.y == u.y && k.map == u.map)
                .map_or(-1, |p| p as i32);
        }
        if c < 0 && u.home != crate::NO_HOME {
            c = i32::from(u.home);
        }
        if c < 0 {
            continue;
        }
        let owner = i32::from(st.cities[c as usize].owner);
        if owner != v && owner != new {
            continue;
        }
        calls.push(format!("claim:{}:{}:{owner}:1:{active}", u.x, u.y));
        // `0x56909a`: the head of the stack, then `0x568fdf` along the next links.
        let mut head = slot;
        loop {
            let p = i32::from(units[head].prev);
            if p < 0 || p as usize == head || p as usize >= units.len() {
                break;
            }
            head = p as usize;
        }
        let mut cur = head as i32;
        while cur >= 0 {
            let w = cur as usize;
            units[w].owner = owner as i8;
            let written = o.units.entry(w).or_default();
            written.0 = owner as u8;
            if units[w].home != crate::NO_HOME
                && i32::from(st.cities[usize::from(units[w].home)].owner) != owner
            {
                units[w].home = c as u16;
                written.1 = Some(c as u16);
            }
            let n = i32::from(units[w].next);
            cur = if n >= 0 && n as usize >= units.len() {
                -1
            } else {
                n
            };
        }
    }
    // A Palace goes back to the most central city of each civ.
    if let Some(c) = central_of(&st.cities, new, map) {
        calls.push(format!("palace:{c}:1:1"));
        o.bytes(0x5f68b4 + nc, &(st.cities[c].x as u16).to_le_bytes());
    }
    st.cities[cap_city].owner = 0xffu8 as i8;
    o.cities.insert(cap_city, 0xff);
    if let Some(c) = central_of(&st.cities, v, map) {
        calls.push(format!("palace:{c}:1:1"));
        o.bytes(0x5f68b4 + vc, &(st.cities[c].x as u16).to_le_bytes());
    }
    o.cities.insert(cap_city, v as u8);
    calls.push(format!("refresh:{}:1", i.current));
    done(o, calls, 1)
}

impl WorldState {
    /// Run the civil war `0x53b99f(victim)` on the world (the capture dispatcher's test, #566):
    /// the verified kernel on the world's own cities, units and tiles, and its writes applied to
    /// the engine. Returns the routine's answer, true when a war happened.
    ///
    /// Engine policy for what the world lacks: the gate `0x4d38ef` was asked by the
    /// caller ([`crate::capital`]) and lets the war go on; the
    /// civ creation `0x488499` runs as slice A only ([`WorldState::host_new_civ`]; the alive bit is
    /// clear, so the start-position search and the first units never run): the new civ takes the
    /// victim's technologies, research progress and rates, and has no unit of its own but those the
    /// war hands over; the names, the box, the redraw, the stamps and the capital column word are not
    /// modelled.
    pub(crate) fn run_civil_war(&mut self, victim: u8) -> bool {
        let palace = (self.cities.iter()).find(|c| {
            c.city_id != 0 && c.map_id == 0 && c.owner & 0x0f == victim.into() && c.has_building(1)
        });
        let at = palace.map_or(0, |c| c.y);
        let v = usize::from(victim & 7);
        let live_units = |s: &Self, c: usize| {
            s.units
                .iter()
                .filter(|u| u.id != 0 && usize::from(u.owner) == c)
                .count() as i16
        };
        let live_cities = |s: &Self, c: usize| {
            s.cities
                .iter()
                .filter(|k| k.city_id != 0 && (k.owner & 0x0f) as usize == c)
                .count() as i16
        };
        let mut unit_words = [0i16; 8];
        let mut city_counts = [0i16; 8];
        for c in 0..8 {
            unit_words[c] = live_units(self, c);
            city_counts[c] = live_cities(self, c);
        }
        let palace = self.cities.iter().find(|c| {
            c.city_id != 0 && c.map_id == 0 && (c.owner & 0x0f) as usize == v && c.has_building(1)
        });
        // The war is on the map of the captured capital; the kernel gets that map alone, in its own rows.
        let here = crate::several_maps::map_of(at);
        let plain = |y: u16| i32::from(crate::several_maps::without_map(y));
        let map_number = |y: u16| crate::several_maps::map_of(y) as i32;
        let capital_x = palace.map_or(0, |c| c.x as i16);
        let cities: Vec<WarCity> = self
            .cities
            .iter()
            .map(|c| WarCity {
                x: i32::from(c.x),
                y: plain(c.y),
                map: i32::from(c.map_id) + map_number(c.y),
                owner: (c.owner & 0xff) as i8,
                size: c.size as u8,
                live: c.city_id != 0,
                palace: c.has_building(1),
            })
            .collect();
        // Stack links: along each tile and owner the head (position 0) has no previous unit. The
        // original's placement joins the stack of a unit's own owner, so a tile of two civs holds
        // two stacks and the war's walk must never cross from one owner's units to another's.
        let mut order: Vec<usize> = (0..self.units.len())
            .filter(|&k| self.units[k].id != 0)
            .collect();
        order.sort_by_key(|&k| {
            (
                self.units[k].x,
                self.units[k].y,
                self.units[k].owner,
                self.units[k].stack_pos,
                k,
            )
        });
        let mut units: Vec<WarUnit> = self
            .units
            .iter()
            .map(|u| WarUnit {
                x: i32::from(u.x),
                y: plain(u.y),
                map: map_number(u.y),
                owner: u.owner as i8,
                home: u.home,
                live: u.id != 0,
                prev: -1,
                next: -1,
            })
            .collect();
        for pair in order.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if (self.units[a].x, self.units[a].y, self.units[a].owner)
                == (self.units[b].x, self.units[b].y, self.units[b].owner)
            {
                units[a].next = b as i16;
                units[b].prev = a as i16;
            }
        }
        let map = SiteMap::from_world(self).alone(here);
        let inputs = WarInputs {
            victim: v,
            turn: self.turn,
            alive: self.ai_state.alive_mask,
            current: -1,
            gate: true,
            new_ok: true,
            unit_words,
            city_counts,
            pops: self.ai_state.population,
            gold: self.treasury[v],
            word_6916: 0,
            government: self.governments[v],
            rates: self.research[v].progress as u16,
            byte_68b8: self.research[v].acquired,
            block: self.techs[v],
            capital_x,
            tiles: (map.width / 2) * map.height,
            cities,
            units,
        };
        let war = civil_war(&inputs, &map);
        if war.answer == 0 {
            return false;
        }
        // The new civ is the highest free slot, as the kernel chooses it.
        let new = (1..8usize)
            .rev()
            .find(|&c| unit_words[c] == 0 && city_counts[c] == 0)
            .unwrap_or(0);
        let picked_leader = self.host_new_civ(new);
        self.apply_war(&war, v, new, picked_leader, here);
        true
    }

    /// The civ creation `0x488499(new)` of the civil war, as the war calls it: **with the new civ's
    /// alive bit clear**, so the routine returns at `0x489235` right after slice A (`new_civ_setup`):
    /// the start-position search and the starting units (slices B and C) never run, and a civil war
    /// creates no unit of its own (the war hands the victim's over). Slice A resets the civ's record,
    /// sets its attitudes with the other civs (drawing from the CRT generator for each computer civ),
    /// clears its treaty rows, picks a leader for a computer civ and draws the advance grants the war
    /// then overwrites with the victim's technology block. Its modelled words are applied through
    /// [`WorldState::apply_new_civ_writes`]; returns whether it picked a leader.
    ///
    /// Engine policy for the inputs the world lacks: the leaders' tribe slots are `index % 7 + 1` (the
    /// `@LEADERS` column 3 of every shipped rules file but Roman Civil Wars'), a leader is "used" when a
    /// civ holds it now, the advance discoverers are civ 0, the advances' knowers come from the civs'
    /// technology blocks, and the civ's slot and note records are empty. The advances the routine would
    /// grant are not applied (the war's block copy covers them).
    pub(crate) fn host_new_civ(&mut self, civ: usize) -> bool {
        use crate::new_civ::{new_civ_setup, Leader};
        let held: Vec<i16> = (1..8).map(|c| self.ai_state.leader_ids[c]).collect();
        let mut leaders = [Leader::default(); 21];
        for (i, l) in leaders.iter_mut().enumerate() {
            l.owner = (i % 7 + 1) as i16;
            l.used = u8::from(held.contains(&(i as i16)));
        }
        let inputs = self.new_civ_inputs(civ, leaders, self.ai_state.alive_mask & !(1u8 << civ));
        let rng = &mut self.combat_rng;
        let init = new_civ_setup(&inputs, &mut || rng.rand(), &|_| false);
        let picked = init.writes.contains_key(&(0x5f68ae + civ as u32 * CIV));
        self.apply_new_civ_writes(&init.writes);
        picked
    }

    /// What the world supplies of the initializer's inputs ([`crate::new_civ::NewCivInputs`]):
    /// the discoverers are civ 0, the knowers come from the technology blocks, and the slot and
    /// note records are empty.
    pub(crate) fn new_civ_inputs(
        &self,
        civ: usize,
        leaders: [crate::new_civ::Leader; 21],
        alive_mask: u8,
    ) -> crate::new_civ::NewCivInputs {
        let mut knowers = [0u8; 100];
        for (k, m) in knowers.iter_mut().enumerate() {
            for c in 0..8 {
                if self.techs[c][k / 8] >> (k % 8) & 1 != 0 {
                    *m |= 1 << c;
                }
            }
        }
        crate::new_civ::NewCivInputs {
            civ: civ as u8,
            human_mask: self.human_mask,
            alive_mask,
            turn: self.turn,
            difficulty: self.difficulty,
            net_mode: 0,
            game_mode: 0,
            box_word: 0,
            leaders,
            preset: [0xff; 8],
            discoverer: [0; 100],
            knowers,
            flags: self.ai_state.civ_flags[civ],
            name_byte: 0,
            slots: [0; 48],
            notes: [(0, 0, -1, 0); 16],
        }
    }

    fn apply_war(&mut self, war: &War, victim: usize, new: usize, picked_leader: bool, map: usize) {
        // The civ tables the new-civ applier models (treasury, government, counts, populations,
        // treaty words, the alive mask).
        self.apply_new_civ_writes(&war.writes);
        let get = |a: u32| war.writes.get(&a).copied();
        if new != 0 {
            let base = new as u32 * CIV;
            // The original's table; ToTPP copies the whole of its own (`0x1001b25c`).
            self.techs[new] = self.techs[victim];
            for (k, b) in self.techs[new][..13].iter_mut().enumerate() {
                if let Some(v) = get(0x5f6900 + base + k as u32) {
                    *b = v;
                }
            }
            self.research[new] = tot_kit::ResearchState {
                progress: match (get(0x5f68b0 + base), get(0x5f68b0 + base + 1)) {
                    (Some(a), Some(b)) => i16::from_le_bytes([a, b]),
                    _ => 0,
                },
                acquired: get(0x5f68b8 + base).unwrap_or(0),
                ..tot_kit::ResearchState::default()
            };
            self.science_rates[new] = self.science_rates[victim];
            self.tax_rates[new] = self.tax_rates[victim];
            if !picked_leader {
                // Slice A found no leader of this slot: the first leader no civ holds.
                let taken: Vec<i16> = (1..8)
                    .filter(|&c| c != new)
                    .map(|c| self.ai_state.leader_ids[c])
                    .collect();
                self.ai_state.leader_ids[new] =
                    (0..21i16).find(|l| !taken.contains(l)).unwrap_or(-1);
            }
        }
        for (&k, &b) in &war.cities {
            let old_owner = (self.cities[k].owner & 15) as u8;
            let item = self.cities[k].building;
            self.cities[k].owner = u16::from(b);
            if old_owner != b && self.cities[k].city_id != 0 {
                self.transfer_production_queue(k, old_owner, item);
            }
        }
        for (&k, &(owner, home)) in &war.units {
            self.units[k].owner = owner;
            if let Some(home) = home {
                self.units[k].home = home;
            }
        }
        for call in &war.calls {
            let f: Vec<&str> = call.split(':').collect();
            match f[0] {
                "known" => {
                    let (k, civ): (usize, usize) = (f[1].parse().unwrap(), f[2].parse().unwrap());
                    // `0x42fa90`: the civ learns the city and its size.
                    let c = &mut self.cities[k];
                    c.known_to |= 1 << civ;
                    c.known_sizes[civ & 7] = c.size as u8;
                }
                "reveal" => {
                    let (x, y): (u16, u16) = (f[1].parse().unwrap(), f[2].parse().unwrap());
                    let y = crate::several_maps::row_on(map, y);
                    let bit: u8 = f[3].parse().unwrap();
                    if let Some(i) = self.map.stored_index(x, y) {
                        self.map.visible[i] |= bit;
                    }
                }
                "claim" => {
                    let (x, y): (u16, u16) = (f[1].parse().unwrap(), f[2].parse().unwrap());
                    let y = crate::several_maps::row_on(map, y);
                    let civ: u8 = f[3].parse().unwrap();
                    if let Some(i) = self.map.stored_index(x, y) {
                        self.map.owner[i] = civ & 0x0f;
                    }
                }
                "palace" => {
                    // `0x4300af(city, 1, 1)` only sets the bit: the captured city keeps its Palace,
                    // and the capture goes on to look for a new one (`0x53cc63`).
                    let k: usize = f[1].parse().unwrap();
                    self.cities[k].buildings[0] |= 1 << 1;
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/central-city-vectors.txt");

    fn list<T: std::str::FromStr>(t: &str) -> Vec<T>
    where
        T::Err: std::fmt::Debug,
    {
        t.split('+').map(|v| v.parse().unwrap()).collect()
    }

    /// `tools/central_city_check.py`: both routines on 2,000 random worlds (1,000 central-city
    /// searches, 687 of them finding a city, and 1,000 transfers).
    #[test]
    fn native_central_city_and_transfer_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut found, mut none, mut moved) = (0, 0, 0);
        for line in VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            let mut w = base.clone();
            w.map.stored_w = f[2].parse::<usize>().unwrap() / 2;
            w.game_flags = if f[3] == "1" { 0x8000 } else { 0 };
            let template = w.cities[0].clone();
            w.cities.clear();
            if f[4] != "-" {
                for (i, c) in f[4].split('+').enumerate() {
                    let v: Vec<i64> = c.split(':').map(|v| v.parse().unwrap()).collect();
                    let mut city = template.clone();
                    (city.x, city.y, city.owner, city.size) =
                        (v[0] as u16, v[1] as u16, v[2] as u16, v[3] as u16);
                    city.city_id = if v[4] == 1 { 1000 + i as u32 } else { 0 };
                    city.map_id = v[5] as u16;
                    w.cities.push(city);
                }
            }
            let civ: u8 = f[1].parse().unwrap();
            let counts: Vec<i16> = list(f[5]);
            let pops: Vec<i16> = list(f[6]);
            w.city_counts.copy_from_slice(&counts);
            w.ai_state.population.copy_from_slice(&pops);
            if f[0] == "central" {
                let expect: i32 = output.parse().unwrap();
                let got = w.central_city(civ).map_or(-1, |i| i as i32);
                assert_eq!(got, expect, "{line}");
                if got < 0 {
                    none += 1;
                } else {
                    found += 1;
                }
                continue;
            }
            let (city, to): (usize, u8) = (f[7].parse().unwrap(), f[8].parse().unwrap());
            if w.cities.is_empty() {
                // The probe's slot 0 is an empty record then: nothing to transfer.
                continue;
            }
            let o: Vec<&str> = output.split(' ').collect();
            let claim = w.transfer_city_counts(city, civ, to);
            assert_eq!(list::<i16>(o[0]), w.city_counts.to_vec(), "{line}");
            assert_eq!(list::<i16>(o[1]), w.ai_state.population.to_vec(), "{line}");
            assert_eq!(o[2].parse::<u16>().unwrap(), w.cities[city].owner, "{line}");
            assert_eq!(o[3], claim, "{line}");
            moved += 1;
        }
        assert!(
            found > 600 && none > 250 && moved > 900,
            "{found} {none} {moved}"
        );
    }

    /// The civ creation of a civil war runs slice A on the world: the mirrored attitudes, a leader of
    /// the new civ's own slot, no treaty with the others, and the CRT draws the advance grants take
    /// (one per advance a human knows, so the technology blocks reach the routine).
    #[test]
    fn hosting_runs_slice_a_for_the_new_civ() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let run = |human_knows: bool| {
            let mut w = base.clone();
            w.turn = 50;
            w.difficulty = 3;
            w.human_mask = 0b10;
            w.techs = [[0; 32]; 8];
            if human_knows {
                w.techs[1] = [0xaa; 32];
            }
            w.ai_state.leader_ids = [0, 6, 0, 1, 2, 3, 4, 5];
            w.ai_state.civ_flags[7] = 0x0101;
            w.ai_state.alive_mask = 0b0111_1111;
            for j in 0..8 {
                w.diplomacy[7][j] = 0xff;
                w.diplomacy[j][7] = 0xff;
            }
            let before = w.combat_rng.draws();
            let picked = w.host_new_civ(7);
            let draws = w.combat_rng.draws() - before;
            (w, picked, draws)
        };
        let (w, picked, quiet) = run(false);
        assert!(picked, "slot 7 has its own leaders");
        assert_eq!(
            w.ai_state.leader_ids[7].rem_euclid(7) + 1,
            7,
            "a leader of its own slot"
        );
        for j in (1..7).filter(|&j| j != 1) {
            let v = w.ai_state.attitudes[7][j];
            assert!((10..90).contains(&v), "attitude to {j}: {v}");
            assert_eq!(w.ai_state.attitudes[j][7], v, "mirrored");
        }
        let human = w.ai_state.attitudes[7][1];
        assert!((10..=75).contains(&human), "to the human: {human}");
        assert_eq!(w.diplomacy[7], [0; 8], "its treaty row is cleared");
        assert!((0..8).all(|j| w.diplomacy[j][7] == 0), "and its column");
        assert!(
            [13, 20].contains(&w.ai_state.leader_ids[7]),
            "an unused leader of the slot"
        );
        assert_eq!(
            w.ai_state.civ_flags[7] & !0x200,
            0x0101,
            "the flag word keeps its bits"
        );
        assert_eq!(w.treasury[7], 0);
        assert_eq!(w.governments[7], 1);
        assert_eq!(w.ai_state.civ_word_1c[7], 0);
        // Technologies a human knows are drawn for (the grant roll), one draw each at difficulty 3.
        let (_, _, busy) = run(true);
        let known = (0..99).filter(|k| 0xaau8 >> (k % 8) & 1 != 0).count() as u64;
        assert_eq!(
            busy,
            quiet + known,
            "one grant roll per advance a human knows"
        );
        // A leader already held counts as used: with two of slot 7's three held, the third is picked.
        let mut w = base.clone();
        w.turn = 50;
        w.human_mask = 0;
        w.ai_state.leader_ids = [0, 6, 13, 0, 0, 0, 0, 0];
        w.ai_state.alive_mask = 0b0111_1111;
        assert!(w.host_new_civ(7));
        assert_eq!(w.ai_state.leader_ids[7], 20);
        // With every leader of the slot held it is still picked (the second pass takes used ones).
        let mut w = base.clone();
        w.turn = 50;
        w.human_mask = 0;
        w.ai_state.leader_ids = [0, 6, 13, 20, 0, 0, 0, 0];
        w.ai_state.alive_mask = 0b0111_1111;
        assert!(w.host_new_civ(7));
    }

    const WAR_VECTORS: &str = include_str!("../../../docs/evidence/civil-war-vectors.txt");

    /// The case generator of `tools/civil_war_check.py` (`Lcg`, `random_case`), draw for draw.
    struct Lcg(u32);

    impl Lcg {
        fn below(&mut self, n: u32) -> u32 {
            self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
            (self.0 >> 16) % n
        }
    }

    fn tile_record(g: &mut Lcg) -> [u8; 6] {
        const FLAGS: [u8; 7] = [0x00, 0x01, 0x02, 0x03, 0x42, 0xc2, 0x82];
        let flags = if g.below(2) != 0 {
            FLAGS[g.below(7) as usize]
        } else {
            g.below(256) as u8
        };
        let b0 = g.below(256) as u8;
        let b2 = g.below(256) as u8;
        let b3 = g.below(4) as u8;
        let b4 = g.below(256) as u8;
        let b5 = g.below(256) as u8;
        [b0, flags, b2, b3, b4, b5]
    }

    fn war_case(seed: u32) -> (WarInputs, SiteMap<'static>) {
        let mut g = Lcg(seed);
        let victim = 1 + g.below(7) as usize;
        let width = 2 * (3 + g.below(3)) as i32;
        let height = 4 + g.below(3) as i32;
        let turn = [0i16, 5, 60, 200][g.below(4) as usize];
        let alive = g.below(256) as u8 | (1u8 << victim);
        let current = g.below(8) as i32;
        let gate = g.below(8) != 0;
        let new_ok = g.below(6) != 0;
        let mut unit_words = [0i16; 8];
        for w in &mut unit_words {
            *w = if g.below(5) != 0 {
                g.below(60) as i16 + 1
            } else {
                0
            };
        }
        let mut city_counts = [0i16; 8];
        for w in &mut city_counts {
            *w = if g.below(3) != 0 {
                g.below(12) as i16 + 1
            } else {
                0
            };
        }
        let free = 1 + g.below(7) as usize;
        if g.below(10) != 0 && free != victim {
            unit_words[free] = 0;
            city_counts[free] = 0;
        }
        city_counts[victim] = city_counts[victim].max(1);
        let mut pops = [0i16; 8];
        for p in &mut pops {
            *p = g.below(90) as i16;
        }
        let gold = g.below(6000) as i32 - 1000;
        let word_6916 = g.below(65536) as u16;
        let government = g.below(256) as u8;
        let rates = g.below(65536) as u16;
        let byte_68b8 = g.below(256) as u8;
        let mut block = [0u8; 32];
        for b in &mut block[..13] {
            *b = g.below(256) as u8;
        }
        let capital_x = g.below(width as u32) as i16;
        let ncity = 1 + g.below(8) as usize;
        let mut cities = Vec::new();
        for _ in 0..ncity {
            let x = g.below(width as u32) as i32;
            let y = g.below(height as u32) as i32;
            let map = i32::from(g.below(6) == 0);
            let owner = if g.below(10) < 6 {
                victim as i8
            } else {
                g.below(8) as i8
            };
            let size = [1u8, 2, 3, 4, 5, 8, 12, 20, 127, 200][g.below(10) as usize];
            let live = g.below(8) != 0;
            let palace = g.below(4) == 0;
            cities.push(WarCity {
                x,
                y,
                map,
                owner,
                size,
                live,
                palace,
            });
        }
        if g.below(10) != 0 {
            let k = g.below(ncity as u32) as usize;
            cities[k].owner = victim as i8;
            cities[k].palace = true;
            cities[k].map = 0;
            cities[k].live = true;
        }
        let pair = g.below(6) == 0;
        if pair && ncity >= 2 {
            // Two cities of the victim on one landmass whose signed sizes cancel (100 and -100).
            for (k, size) in [(0, 100u8), (1, 156)] {
                cities[k] = WarCity {
                    owner: victim as i8,
                    size,
                    live: true,
                    map: 0,
                    ..cities[k]
                };
            }
        }
        let count = (width / 2 * height + width / 2 + 2) as usize;
        let mut records: [Vec<[u8; 6]>; 2] = [Vec::new(), Vec::new()];
        for m in &mut records {
            *m = (0..count).map(|_| tile_record(&mut g)).collect();
        }
        if pair && ncity >= 2 {
            let at = |c: &WarCity| (width / 2 * c.y + (c.x >> 1)) as usize;
            let (a, b) = (at(&cities[0]), at(&cities[1]));
            records[0][a][3] = 0;
            records[0][b][3] = 0;
        }
        for c in &cities {
            let index = (width / 2 * c.y + (c.x >> 1)) as usize;
            let rec = &mut records[c.map as usize][index];
            if g.below(4) != 0 {
                rec[1] = (rec[1] & !0xc2) | 0x02;
            }
            let nibble = if g.below(4) != 0 { c.owner as u8 } else { 0xf };
            rec[5] = (rec[5] & 0x0f) | (nibble << 4);
        }
        let nunit = g.below(13) as usize;
        let mut units = Vec::new();
        for _ in 0..nunit {
            let (x, y, map) = if g.below(2) != 0 {
                let k = &cities[g.below(ncity as u32) as usize];
                (k.x, k.y, k.map)
            } else {
                let x = g.below(width as u32) as i32;
                let y = g.below(height as u32) as i32;
                (x, y, i32::from(g.below(5) == 0))
            };
            let owner = if g.below(10) < 6 {
                victim as i8
            } else {
                g.below(8) as i8
            };
            let home = if g.below(4) < 2 {
                crate::NO_HOME
            } else {
                g.below(ncity as u32) as u16
            };
            let live = g.below(6) != 0;
            units.push(WarUnit {
                x,
                y,
                map,
                owner,
                home,
                live,
                prev: -1,
                next: -1,
            });
        }
        let mut order: Vec<usize> = (0..nunit).collect();
        for k in (1..nunit).rev() {
            let j = g.below(k as u32 + 1) as usize;
            order.swap(k, j);
        }
        let mut last: std::collections::HashMap<(i32, i32, i32, i8), usize> = Default::default();
        for &k in &order {
            let u = units[k];
            if !u.live {
                continue;
            }
            let key = (u.x, u.y, u.map, u.owner);
            if let Some(&p) = last.get(&key) {
                units[k].prev = p as i16;
                units[p].next = k as i16;
            }
            last.insert(key, k);
        }
        let [m0, m1] = records;
        let map = SiteMap {
            live: None,
            width,
            height,
            active: 0,
            outside: [0; 6],
            active_tiles: m0,
            maps: [Vec::new(), m1, Vec::new(), Vec::new()],
            landing: [[0; 16]; 4],
            map_mask: 0,
            active_seed: 0,
            seeds: [0; 4],
            cities: Vec::new(),
            flat: false,
        };
        let inputs = WarInputs {
            victim,
            turn,
            alive,
            current,
            gate,
            new_ok,
            unit_words,
            city_counts,
            pops,
            gold,
            word_6916,
            government,
            rates,
            byte_68b8,
            block,
            capital_x,
            tiles: width / 2 * height,
            cities,
            units,
        };
        (inputs, map)
    }

    fn war_line(w: &War) -> String {
        // Every byte at its address, as the original wrote it.
        let mut all = w.writes.clone();
        for (&k, &owner) in &w.cities {
            all.insert(CITIES + CITY * k as u32 + 0xa, owner);
        }
        for (&k, &(owner, home)) in &w.units {
            all.insert(UNITS + UNIT * k as u32 + 9, owner);
            if let Some(home) = home {
                all.insert(UNITS + UNIT * k as u32 + 0x12, home as u8);
            }
        }
        let writes = if all.is_empty() {
            "-".to_string()
        } else {
            all.iter()
                .map(|(a, v)| format!("{a:x}={v:x}"))
                .collect::<Vec<_>>()
                .join(",")
        };
        let calls = if w.calls.is_empty() {
            "-".to_string()
        } else {
            w.calls.join(",")
        };
        format!("{} {writes} {calls}", w.answer)
    }

    /// ToTPP's many cities: what the war gives to a city goes to that city and to nothing else, though the original's
    /// addresses of the cities from 480 on are those of its units.
    #[test]
    fn a_war_among_many_cities_hits_its_own() {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let (mut town, mut soldier) = (w.cities[0].clone(), w.units[0].clone());
        (town.owner, soldier.owner, soldier.home) = (1, 1, 7);
        w.cities = vec![town; 1024];
        w.units = vec![soldier; 64].into();
        let taken: Vec<usize> = (400..1024).step_by(3).collect();
        let war = War {
            answer: 1,
            writes: BTreeMap::new(),
            cities: taken.iter().map(|&k| (k, 5)).collect(),
            units: [(3, (5, Some(1000))), (4, (5, None))].into(),
            calls: vec![],
        };
        let before = (w.treasury, w.governments, w.ai_state.alive_mask);
        w.apply_war(&war, 1, 0, true, 0);
        for (k, city) in w.cities.iter().enumerate() {
            let owner = if taken.contains(&k) { 5 } else { 1 };
            assert_eq!(city.owner, owner, "city {k}");
        }
        for (k, unit) in w.units.iter().enumerate() {
            let want = match k {
                3 => (5, 1000),
                4 => (5, 7),
                _ => (1, 7),
            };
            assert_eq!((unit.owner, unit.home), want, "unit {k}");
        }
        assert_eq!(before, (w.treasury, w.governments, w.ai_state.alive_mask));
    }

    /// `tools/civil_war_check.py`: the whole routine `0x53b99f` on 2,000 seeded contexts (1,184
    /// wars, 98 of them split by landmass), every byte written and every callee not run compared.
    #[test]
    fn native_civil_war_vectors() {
        let (mut wars, mut by_landmass, mut by_distance, mut units) = (0, 0, 0, 0);
        let mut n = 0;
        for line in WAR_VECTORS.lines().filter(|l| !l.starts_with('#')) {
            let (input, output) = line.split_once(" -> ").unwrap();
            let seed: u32 = input.split(' ').next().unwrap().parse().unwrap();
            let (inputs, map) = war_case(seed);
            let got = civil_war(&inputs, &map);
            assert_eq!(war_line(&got), output, "{line}");
            n += 1;
            if got.answer == 1 {
                wars += 1;
                if got
                    .calls
                    .iter()
                    .any(|c| c.starts_with("claim:") && c.ends_with(":1:0"))
                {
                    by_landmass += 1;
                }
                by_distance +=
                    usize::from(got.calls.iter().filter(|c| c.starts_with("known:")).count() > 0);
                units += usize::from(!got.units.is_empty());
            }
        }
        assert_eq!(n, 2000);
        assert!(wars > 1100 && by_landmass > 80 && by_distance > 1000 && units > 300);
    }
}
