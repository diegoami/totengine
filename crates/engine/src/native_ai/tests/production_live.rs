//! What a city builds next, in games of the installed scenarios, held against the original's own chooser on the same
//! positions by `tools/production_live_check.py`.

use super::land_whole::{export_rules, export_world, overlay};
use super::settler_whole::settler_overlays;
use super::visits_live::{visit_overlays, visit_rules};
use super::*;
use crate::native_ai::production::inputs::Facts;
use crate::original_production::chooser_wrapper::Outcome;
use std::cell::RefCell;
use std::fmt::Write as _;
use std::io::Write;

/// One question in so many is kept, and what of them has been.
struct Watch {
    every: u32,
    asked: u32,
    game: usize,
    out: Vec<u8>,
    engine: String,
}

thread_local! {
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
}

const CIV: u32 = 0x5f68a0;
const CIV_STRIDE: u32 = 3348;

/// A city was asked and `outcome` is the answer; the world is as it was before, and `left` the state the answer
/// leaves the AI's random numbers in.
pub(in crate::native_ai) fn asked(
    w: &WorldState,
    rules: &Rules,
    (ai, left): (&NativeAi, u32),
    facts: &Facts,
    city: usize,
    active_civ: u8,
    outcome: &Outcome,
) {
    WATCH.with_borrow_mut(|watch| {
        let Some(watch) = watch else { return };
        watch.asked += 1;
        if watch.asked % watch.every != 0 {
            return;
        }
        let mut w = w.clone();
        w.native_ai = Some(Box::new(ai.clone()));
        let out = &mut watch.out;
        writeln!(out, "world {}", w.units.len()).unwrap();
        export_world(out, &w, rules);
        settler_overlays(out, &w, rules);
        visit_overlays(out, &w, rules);
        production_overlays(out, &w, rules, ai, facts, active_civ);
        let owner = w.cities[city].owner & 15;
        writeln!(
            out,
            "unit {}/{}:{city}:{:08x} {owner} {city}",
            watch.game,
            w.turn,
            ai.rng.state()
        )
        .unwrap();
        let trace = &outcome.choice.trace;
        let improvements: Vec<_> = trace
            .improvements
            .iter()
            .map(|i| format!("{i:?}"))
            .collect();
        writeln!(
            watch.engine,
            "{}|{}|{:?}|{:?}|{}|{left:08x}",
            outcome.application.production.code(),
            outcome.choice.choice,
            outcome.choice.end,
            outcome.choice.scores,
            improvements.join(";")
        )
        .unwrap();
    });
}

/// What the chooser reads and a unit's turn does not.
fn production_overlays(
    out: &mut impl Write,
    w: &WorldState,
    rules: &Rules,
    ai: &NativeAi,
    facts: &Facts,
    active_civ: u8,
) {
    let input = facts.inputs();
    let situation = &input.situation;
    for (slot, city) in w.cities.iter().enumerate().filter(|(_, c)| c.city_id != 0) {
        let base = 0x5fd150 + 92 * slot as u32;
        overlay(out, base + 0x1e, &city.shield_box.to_le_bytes());
        overlay(out, base + 0x53, &[city.gross_shields]);
    }
    for (item, advance) in input.rules.eligibility.item_advances.iter().enumerate() {
        let row = rules.section("IMPROVE").and_then(|s| s.rows.get(item));
        let number = |field: usize| {
            row.and_then(|r| r.get(field))
                .and_then(|v| v.trim().parse::<i32>().ok())
                .unwrap_or_default() as u8
        };
        let record = [number(1), number(2), *advance as u8];
        overlay(out, 0x5f6684 + 8 * item as u32, &record);
    }
    let (economy, cached) = (situation.totals, &input.cached);
    for (address, value) in [
        (0x653848, economy.food),
        (0x653888, economy.settler_food),
        (0x653858, economy.settlers),
        (0x65384c, economy.shields),
        (0x6537e8, economy.support),
        (0x6537ec, cached.shield_waste),
        (0x653800, economy.trade_lost),
        (0x653850, economy.trade),
        (0x6537d0, economy.happy),
        (0x653828, economy.unhappy),
        (0x653864, cached.aggressive_units),
        (0x65388c, cached.supported_units),
    ] {
        overlay(out, address, &value.to_le_bytes());
    }
    for civ in 0..8u8 {
        let (base, c) = (CIV + CIV_STRIDE * u32::from(civ), usize::from(civ));
        let facts = &input.civs[c];
        overlay(out, base + 0x1b, &[facts.science_rate]);
        overlay(out, base + 0x6e, &facts.unit_count.to_le_bytes());
        overlay(out, base + 0xe0, &input.active_unit_counts[c]);
        overlay(out, base + 0xad2, &[facts.scoring.government_score as u8]);
        let best = ai.production.cities.best_production(civ).unwrap();
        overlay(out, base + 0xad0, &best.to_le_bytes());
        overlay(out, base + 0x0e, &w.ai_state.leader_ids[c].to_le_bytes());
        let row = usize::try_from(w.ai_state.leader_ids[c])
            .ok()
            .and_then(|slot| rules.section("LEADERS").and_then(|s| s.rows.get(slot)));
        let trait_of = |field: usize| {
            row.and_then(|r| r.get(field))
                .and_then(|v| v.trim().parse::<i8>().ok())
                .unwrap_or_default() as u8
        };
        let traits = [trait_of(7), trait_of(8), trait_of(9)];
        if let Ok(leader) = u32::try_from(w.ai_state.leader_ids[c]) {
            overlay(out, 0x606f48 + 60 * leader, &traits);
        }
    }
    // Which civs may build a type, and on which maps it may not be built.
    for (kind, unit) in input.rules.eligibility.units.iter().enumerate() {
        let masks = [unit.civ_mask, unit.forbidden_maps];
        overlay(out, 0x5f4714 + 40 * kind as u32, &masks);
    }
    let game = &input.game;
    let small = [
        (0x607655, active_civ),
        (0x607770, game.leading_human),
        (0x607771, game.first_human),
        (0x607781, game.strongest_civ),
        (0x607657, game.player_civ),
        (0x607782, game.family),
    ];
    for (address, value) in small {
        overlay(out, address, &[value]);
    }
    overlay(out, 0x6031b8, &1u32.to_le_bytes());
    overlay(out, 0x6287e8, &input.human_wonder_group_minimum);
}

/// `TOTENGINE_PRODUCTION`: a list of `FILE|SEED|TURNS|EVERY`, divided by `;`.
#[test]
#[ignore = "native oracle input export, invoked by tools/production_live_check.py"]
fn export_production_live() {
    let path = std::env::var("TOTENGINE_PRODUCTION_EXPORT").expect("path to the scratch files");
    let games = std::env::var("TOTENGINE_PRODUCTION").expect("the games");
    std::thread::scope(|scope| {
        for (game, line) in (1..).zip(games.split(';')) {
            let path = &path;
            scope.spawn(move || {
                let f: Vec<&str> = line.split('|').collect();
                let (seed, turns, every) = (f[1], f[2], f[3]);
                let s = scenarios::installed(f[0]).expect("CIVTOT_HOME with the scenarios");
                let input = crate::human::ScenarioInput {
                    path: &s.path,
                    snapshot: &s.bytes,
                    rules: s.rules.clone(),
                    events: s.events.clone(),
                };
                let viewer = tot_kit::parse_sav(&s.bytes).unwrap().player_civ.max(1);
                let mut session = HumanSession::watch_scenario(
                    input,
                    viewer,
                    AiPolicy::OriginalUnits1,
                    seed.parse().unwrap(),
                )
                .unwrap();
                WATCH.set(Some(Watch {
                    every: every.parse().unwrap(),
                    asked: 0,
                    game,
                    out: Vec::new(),
                    engine: String::new(),
                }));
                let last = session.view().observation.turn + turns.parse::<i16>().unwrap();
                // The view is dear: once a round.
                while let Some(step) = session.watch_step() {
                    if step.civ.is_none() {
                        let view = session.view();
                        if view.observation.turn >= last || view.game_over.is_some() {
                            break;
                        }
                    }
                }
                let watch = WATCH.take().unwrap();
                let mut rules = s.rules.clone();
                rules.end_unit_table();
                let mut out = Vec::new();
                visit_rules(&mut out, &rules);
                export_rules(&mut out, &rules);
                out.extend(watch.out);
                std::fs::write(format!("{path}.{game}"), out).unwrap();
                std::fs::write(format!("{path}.{game}.engine"), watch.engine).unwrap();
            });
        }
    });
}
