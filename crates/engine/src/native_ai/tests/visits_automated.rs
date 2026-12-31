//! A person's automated Settlers held against the original's person's turn `0x47355b`: authored situations on
//! small generated worlds in which one civ is a person's. The probe `tools/automate_visit_check.py` has the
//! original play the turn; the replay has the unit work again and compares every run.

use super::land_whole::{export_rules, export_world, overlay};
use super::settler_whole::settler_overlays;
use super::visits_live::{one_visit, visit_overlays, visit_rules, Visit};
use super::visits_staged::{staged_rules, Stage, SOLID, TRANSPORT};
use super::{campaign, config};
use crate::campaign::Campaign;
use crate::native_ai::automated::Work;
use crate::rng::{GameRng, OrigRng};
use crate::unit_orders::{NONE, SENTRY};
use crate::WorldState;
use std::fs::File;
use std::io::{BufWriter, Write};
use tot_kit::Rules;

const SEEDS: u32 = 6;
const PER_SEED: usize = 400;
const VECTORS: &str = include_str!("../../../../../docs/evidence/automate-visit-vectors.txt");
const SETTLERS: u8 = 0;
const KINDS: usize = 10;

impl Stage<'_> {
    /// Roads or railroads over the land around `at`.
    fn lay(&mut self, at: (u16, u16), reach: i32, rail: bool, percent: usize) {
        let mut land = self.near(&self.tiles(false), at, 0..=reach);
        land.push(at);
        for (x, y) in land {
            if self.chance(percent) {
                let i = self.w.map.stored_index(x, y).unwrap();
                self.w.map.improvements[i] |= if rail { 0x30 } else { 0x10 };
                self.w.map.road[i] = true;
                self.w.map.rail[i] |= rail;
            }
        }
    }

    /// One situation of an automated Settlers unit.
    fn automate(&mut self, kind: usize) -> Option<usize> {
        let (civ, rival) = (self.civ, self.rival);
        let land = self.tiles(false);
        let homes: Vec<_> = self
            .cities(civ)
            .into_iter()
            .map(|c| self.city_tile(c))
            .collect();
        let camps: Vec<_> = (self.w.units.iter().filter(|u| u.id != 0 && u.owner == civ))
            .map(|u| (u.x, u.y))
            .collect();
        let home = self.pick(if homes.is_empty() { &camps } else { &homes })?;
        let near = self.near(&land, home, 1..=5);
        let at = match kind {
            // In a city of its own, aboard a ship at sea, or anywhere.
            0 => home,
            1 => self.pick(&self.tiles(true))?,
            2 => self.pick(&land)?,
            _ => self.pick(&near)?,
        };
        if kind == 1 {
            self.put(TRANSPORT, civ, at, NONE);
        }
        let slot = self.put(SETTLERS, civ, at, NONE);
        match kind {
            // At work already.
            3 => self.w.units[slot].orders = 4 + self.draw(7) as u8,
            // On its way.
            4 | 5 => {
                let reach = if kind == 4 { 1..=6 } else { 7..=40 };
                let to = self.pick(&self.near(&land, at, reach))?;
                self.send(slot, to);
            }
            // Rivals about.
            6 => {
                for _ in 0..1 + self.draw(3) {
                    let spot = self.near(&land, at, 1..=3);
                    let spot = self.pick(&spot).filter(|&t| self.free(t))?;
                    self.put(SOLID, rival, spot, NONE);
                }
                if self.chance(50) {
                    let to = self.pick(&self.near(&land, at, 2..=8))?;
                    self.send(slot, to);
                }
            }
            // Railroads, whole or with gaps, and a way over them.
            7 | 8 => {
                let whole = if self.chance(60) { 100 } else { 75 };
                self.lay(at, 24, true, whole);
                if kind == 8 {
                    let to = self.pick(&self.near(&land, at, 3..=30))?;
                    self.send(slot, to);
                }
            }
            _ => {}
        }
        if self.chance(40) {
            self.lay(at, 4, false, 60);
        }
        if self.chance(25) {
            self.tire(slot);
        }
        if self.chance(85) {
            // As the strategy pass leaves a person's Settlers; one made during the turn has no mark yet.
            self.w.memory_mut(slot).flags |= crate::strategy_tables::MARK_FOUNDER;
        }
        if self.chance(20) {
            self.w.memory_mut(slot).wait = self.draw(48) as u8;
        }
        if self.chance(10) {
            self.w.memory_mut(slot).step = self.draw(8) as u8;
        }
        Some(slot)
    }
}

/// A situation: its key, the world, the unit and the answers to "Continue moving unit?", yes first.
struct Situation {
    key: String,
    world: WorldState,
    unit: usize,
    yes: usize,
}

/// The world of a seed: games of the original's unit AI after 90 and 40 rounds; and the opening of a game whose
/// opponents are `builtin-1`, and its fortieth round, where a person's units have a state of their own.
fn ground(seed: u32) -> WorldState {
    let rounds = [40, 90][seed as usize % 2];
    if seed <= 4 {
        let mut world = campaign(seed, rounds).game.world;
        world.native_ai.as_mut().unwrap().regions = crate::region::RegionCache::lazy();
        return world;
    }
    let policy = crate::campaign::AiPolicy::BuiltIn1;
    let rules = crate::native_ai::tests::rules();
    let mut campaign = Campaign::with_policy(config(seed), rules, policy).unwrap();
    campaign
        .advance(if seed == 5 { 0 } else { rounds })
        .unwrap();
    campaign.game.world
}

fn situations(seed: u32, rules: &Rules) -> Vec<Situation> {
    let base = ground(seed);
    let civs: Vec<u8> = (1..8u8)
        .filter(|&c| {
            base.units.iter().any(|u| u.id != 0 && u.owner == c)
                && (seed > 4 || base.city_counts[usize::from(c)] > 0)
        })
        .collect();
    let mut rng = OrigRng::new(0xa070 + seed);
    let (mut out, mut number) = (Vec::new(), 0);
    while out.len() < PER_SEED {
        number += 1;
        let civ = civs[rng.next_below(civs.len() as u32) as usize];
        let rival = civs[rng.next_below(civs.len() as u32) as usize];
        if civ == rival {
            continue;
        }
        let mut stage = Stage::new(base.clone(), rules, rng.next_u32(), civ, rival);
        stage.w.human_mask = 1 << civ;
        stage.w.let_automation_work(civ);
        if stage.w.native_ai.is_none() {
            // The tables of the person's own pass.
            stage.w.begin_automation(rules, civ, true);
            stage.w.share_automation_state();
        }
        // The person is none of the civs the policy runs.
        let run_by_policy = !(1 << civ);
        stage.w.native_ai.as_mut().unwrap().civs &= run_by_policy;
        // The probe passes over the window of a talk, so a meeting leaves its marks at once.
        stage.w.native_ai.as_mut().unwrap().lent = true;
        if stage.chance(70) {
            for (a, b) in [(civ, rival), (rival, civ)] {
                stage.w.diplomacy[usize::from(a)][usize::from(b)] = 0x2001;
            }
        }
        let kind = number % KINDS;
        let Some(unit) = stage.automate(kind) else {
            continue;
        };
        // The person's other units have nothing left: the turn comes to this one alone.
        for (slot, u) in stage.w.units.iter_mut().enumerate() {
            if u.owner == civ && slot != unit {
                u.moves_left = 0;
            }
        }
        stage.w.units[unit].automated = true;
        stage.w.mark_turn_begun(civ);
        stage.w.reveal(rules, civ);
        stage.w.combat_rng = crate::combat::CrtRand::new(stage.rng.next_u32());
        let yes = usize::from(stage.chance(25));
        // As in the staged visits.
        if number % 2 == 1 {
            for slot in 0..stage.w.units.len() {
                stage.w.set_noticed(slot, stage.w.watchers(rules, slot));
            }
        }
        let crt = stage.w.combat_rng.state();
        let key = format!("{seed}/{number}-{kind}:{unit}:{yes}:{crt:08x}");
        let world = stage.w;
        out.push(Situation {
            key,
            world,
            unit,
            yes,
        });
    }
    out
}

/// The unit's turn, with the box answered; how often it came up, and whether the unit is automated still.
fn made(s: &Situation, rules: &Rules) -> (Visit, usize, bool) {
    let mut w = s.world.clone();
    let civ = w.units[s.unit].owner;
    w.ask_about_long_moves(civ);
    let id = w.units[s.unit].id;
    let mut boxes = 0;
    let mut visit = one_visit(|| {
        let mut work = w.work_automated(rules, None, civ, s.unit, true, None);
        while let Work::Asks(at) = work {
            boxes += 1;
            if boxes > s.yes {
                w.stop_automation(s.unit);
            }
            work = w.work_automated(rules, None, civ, s.unit, false, Some(at));
        }
    });
    if boxes > s.yes {
        visit.answered_no(&w);
    }
    let civs = |w: &WorldState| w.native_ai.as_ref().unwrap().civs;
    assert_eq!(civs(&w), civs(&s.world), "the state is only lent");
    let u = &w.units[s.unit];
    (visit, boxes, u.id == id && u.automated)
}

#[test]
#[ignore = "native oracle input export, invoked by tools/automate_visit_check.py"]
fn export_automated_visits() {
    let rules = staged_rules();
    let path = std::env::var("TOTENGINE_AUTOMATED_EXPORT").expect("path to the scratch files");
    std::thread::scope(|scope| {
        for seed in 1..=SEEDS {
            let (rules, path) = (&rules, &path);
            scope.spawn(move || {
                let mut out = BufWriter::new(File::create(format!("{path}.{seed}")).unwrap());
                let mut ours = String::new();
                visit_rules(&mut out, rules);
                export_rules(&mut out, rules);
                for s in situations(seed, rules) {
                    writeln!(out, "world {}", s.world.units.len()).unwrap();
                    export_world(&mut out, &s.world, rules);
                    settler_overlays(&mut out, &s.world, rules);
                    visit_overlays(&mut out, &s.world, rules);
                    overlay(&mut out, 0x5d5850, &(-1i32).to_le_bytes());
                    let owner = s.world.units[s.unit].owner;
                    writeln!(out, "unit {} {owner} {}", s.key, s.unit).unwrap();
                    let (visit, boxes, automated) = made(&s, rules);
                    let line = visit.line(&s.world, rules);
                    ours += &format!("{boxes},{}|{line}", u8::from(automated));
                }
                out.flush().unwrap();
                std::fs::write(format!("{path}.{seed}.engine"), ours).unwrap();
            });
        }
    });
}

/// The turns of one seed against their native lines: how many were asked "Continue moving unit?", founded a
/// city and lost the mark.
fn replay(seed: u32, rules: &Rules, vectors: &[&str]) -> [usize; 3] {
    let situations = situations(seed, rules);
    assert_eq!(situations.len(), vectors.len());
    let mut seen = [0; 3];
    for (s, line) in situations.iter().zip(vectors) {
        let (key, native) = line.split_once(' ').unwrap();
        assert_eq!(key, s.key);
        let f: Vec<&str> = native.split(" | ").collect();
        let (visit, boxes, automated) = made(s, rules);
        let after = format!("{boxes},{}", u8::from(automated));
        let runs = visit.agrees(&format!("{} | {} | {}", f[0], f[1], f[3]));
        if runs.is_err() || f[2] != "-" && f[2] != after {
            let ours = visit.runs.join(" / ");
            panic!("{key}: {runs:?} {after}\nnative {native}\nengine {ours}");
        }
        seen[0] += usize::from(boxes > 0);
        seen[1] += usize::from(f[1] == "found-city");
        seen[2] += usize::from(f[2].ends_with(",0"));
    }
    seen
}

#[test]
fn native_automated_visits() {
    let rules = staged_rules();
    let vectors: Vec<&str> = VECTORS.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(vectors.len(), SEEDS as usize * PER_SEED);
    let seen = std::thread::scope(|scope| {
        let parts: Vec<_> = (1..=SEEDS)
            .zip(vectors.chunks(PER_SEED))
            .map(|(seed, lines)| {
                scope.spawn({
                    let rules = &rules;
                    move || replay(seed, rules, lines)
                })
            })
            .collect();
        parts.into_iter().fold([0; 3], |sum, part| {
            let part = part.join().unwrap();
            std::array::from_fn(|k| sum[k] + part[k])
        })
    });
    assert!(seen[0] >= 40 && seen[1] >= 50 && seen[2] >= 5, "{seen:?}");
}

/// A person's civ of a settled world, with two Settlers side by side, the first automated.
fn two_settlers(rules: &Rules) -> (WorldState, u8, [usize; 2]) {
    let world = ground(2);
    let civ = (1..8).max_by_key(|&c| world.city_counts[c]).unwrap() as u8;
    let mut stage = Stage::new(world, rules, 5, civ, 0);
    stage.w.human_mask = 1 << civ;
    stage.w.native_ai.as_mut().unwrap().civs &= !(1 << civ);
    let home = stage.city_tile(stage.cities(civ)[0]);
    let land = stage.near(&stage.tiles(false), home, 1..=1);
    let units = [0, 1].map(|_| stage.put(SETTLERS, civ, land[0], NONE));
    stage.w.units[units[0]].automated = true;
    stage.w.let_automation_work(civ);
    stage.w.mark_turn_begun(civ);
    (stage.w, civ, units)
}

/// The pass at a turn's start sends the automated unit where work is asked for, and nobody else; one that makes
/// up for the tables during the turn sends nobody. All Settlers get the worker's mark.
#[test]
fn an_automated_unit_is_sent_where_work_is_asked_for() {
    let rules = staged_rules();
    let (mut base, civ, units) = two_settlers(&rules);
    let from = (base.units[units[0]].x, base.units[units[0]].y);
    let land = base.map.landmass[base.map.stored_index(from.0, from.1).unwrap()];
    let stage = Stage::new(base.clone(), &rules, 5, civ, 0);
    let far = stage.near(&stage.tiles(false), from, 4..=6);
    let same =
        |t: &&(u16, u16)| base.map.landmass[base.map.stored_index(t.0, t.1).unwrap()] == land;
    let to = *far.iter().find(same).unwrap();
    let notes = &mut base.native_ai.as_mut().unwrap().tables[usize::from(civ)].notes;
    for note in notes.iter_mut() {
        note.kind = -1;
    }
    (notes[0].x, notes[0].y, notes[0].map) = (to.0 as i16, to.1 as i16, 0);
    (notes[0].kind, notes[0].value) = (0x15, 6);
    let before = |w: &WorldState, u: usize| (w.units[u].orders, w.units[u].goto);
    for late in [false, true] {
        let mut w = base.clone();
        w.memory_mut(units[0]).wait = 9;
        w.begin_automation(&rules, civ, late);
        let sent = (crate::goto::GOTO, Some(to));
        let stands = before(&base, units[0]);
        assert_eq!(before(&w, units[0]), if late { stands } else { sent });
        assert_eq!(before(&w, units[1]), stands);
        assert_eq!(w.memory_of(units[0]).wait, if late { 9 } else { 0 });
        for unit in units {
            assert_ne!(
                w.memory_of(unit).flags & crate::strategy_tables::MARK_FOUNDER,
                0
            );
        }
    }
}

/// The cities of a person ask for work once automated units work, and not before (`0x4cb6ec`).
#[test]
fn cities_ask_automated_units_for_work() {
    let rules = staged_rules();
    let (mut base, civ, units) = two_settlers(&rules);
    // Pollution near the city calls for them.
    let (x, y) = (base.units[units[0]].x, base.units[units[0]].y);
    let tile = base.map.stored_index(x, y).unwrap();
    base.map.improvements[tile] |= 0x80;
    let asked = |works: bool| {
        let mut w = base.clone();
        let own = usize::from(civ);
        if !works {
            w.automation = Default::default();
        }
        for note in &mut w.native_ai.as_mut().unwrap().tables[own].notes {
            note.kind = -1;
        }
        for k in 0..w.cities.len() {
            if w.cities[k].city_id != 0 && w.cities[k].owner == u16::from(civ) {
                w.city_phase(&rules, k, &mut Default::default(), true);
            }
        }
        let notes = w.native_ai.unwrap().tables[own].notes;
        notes.iter().filter(|n| n.kind == 0x15).count()
    };
    assert!(asked(true) > 0);
    assert_eq!(asked(false), 0);
}

/// A fortified or sleeping automated unit is not chosen: it stays with its movement.
#[test]
fn an_automated_unit_asleep_stays() {
    let rules = staged_rules();
    let (base, civ, [unit, _]) = two_settlers(&rules);
    for orders in [crate::unit_orders::FORTIFIED, SENTRY] {
        let mut w = base.clone();
        w.units[unit].orders = orders;
        let was = (w.units[unit].x, w.units[unit].moves_left, orders);
        assert_eq!(
            w.work_automated(&rules, None, civ, unit, true, None),
            Work::Done
        );
        let u = &w.units[unit];
        assert_eq!((u.x, u.moves_left, u.orders), was);
    }
}

/// The fingerprint knows the mark and the unit's memory once automated units work, and nothing of them before.
#[test]
fn an_automated_unit_is_in_the_fingerprint() {
    let (base, _, [unit, _]) = two_settlers(&staged_rules());
    let sum = |works: bool, change: &dyn Fn(&mut WorldState)| {
        let mut w = base.clone();
        if !works {
            w.automation = Default::default();
        }
        change(&mut w);
        w.checksum()
    };
    let same: &dyn Fn(&mut WorldState) = &|_| ();
    let unmarked: &dyn Fn(&mut WorldState) = &|w| w.units[unit].automated = false;
    let sent: &dyn Fn(&mut WorldState) = &|w| w.memory_mut(unit).mission = 0x30;
    for change in [unmarked, sent] {
        assert_ne!(sum(true, same), sum(true, change));
        assert_eq!(sum(false, same), sum(false, change));
    }
    assert_ne!(sum(true, same), sum(false, same));
}

/// Only the original's civs hold talks with a person. In a game against others, an automated unit that comes
/// to stand beside a rival brings the contact at once and leaves nobody waiting for a talk.
#[test]
fn an_automated_unit_meets_without_a_talk_where_nobody_holds_one() {
    let rules = staged_rules();
    let (base, civ, _) = two_settlers(&rules);
    let other = (1..8).find(|&c| c != civ && base.civ_alive(c)).unwrap();
    let meet = |lent: bool| {
        let mut w = base.clone();
        (w.human_mask, w.turn) = (1 << civ, 30);
        w.diplomacy = [[0; 8]; 8];
        if lent {
            w.native_ai = None;
        }
        w.with_unit_ai(civ, |w| w.meet_natively(&rules, civ, other));
        (w.diplomacy[usize::from(civ)][usize::from(other)] & 1, w)
    };
    let (contact, w) = meet(true);
    assert_eq!(contact, 1, "contact");
    assert!(w.native_ai.is_none() && w.automation.block.as_ref().unwrap().waiting.is_empty());
    // Against the original's civs the emissary comes first.
    let (contact, w) = meet(false);
    assert_eq!(contact, 0);
    assert!(w.talk_is_due());
}
