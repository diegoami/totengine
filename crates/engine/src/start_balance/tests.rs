use super::*;
use crate::newgame::{generate_for, NewGameConfig};
use crate::MapState;

const VECTORS: &str = include_str!("../../../../docs/evidence/start-balance-vectors.txt");
const RULES: &str = include_str!("../../../../docs/evidence/civ-pass-rules.txt");

/// The case generator of `tools/start_balance_check.py` (`a_case`), draw for draw.
struct Lcg(u32);

impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        self.0 >> 16
    }

    fn below(&mut self, n: u32) -> u32 {
        self.next() % n
    }

    fn pick(&mut self, from: &[u32]) -> u32 {
        from[self.below(from.len() as u32) as usize]
    }
}

pub(crate) fn a_case(base: &WorldState, seed: u32) -> (WorldState, CrtRand) {
    let mut g = Lcg(seed);
    let mut w = base.clone();
    let stored_w = g.pick(&[12, 20, 40, 50]) as usize;
    let stored_h = g.pick(&[16, 30, 50]) as usize;
    let n = stored_w * stored_h;
    w.game_flags = if g.below(3) == 0 { 0x8000 } else { 0 };
    w.difficulty = g.below(6) as u8;
    w.game_mode = g.pick(&[0, 0, 0, 1, 2]) as u8;
    // The probe draws every alternative before it takes one.
    let all = [0, 0, 1 << g.below(8), 1 << g.below(8), g.below(256)];
    w.human_mask = all[g.below(5) as usize] as u8;
    w.ai_state.leader_ids = std::array::from_fn(|_| g.below(21) as i16);
    let bands = 1 + g.below(5) as usize;
    let sizes = (0..8)
        .map(|_| {
            let all = [
                g.below(50),
                50 + g.below(50),
                100 + g.below(60),
                140 + g.below(400),
            ];
            all[g.below(4) as usize] as i16
        })
        .collect();
    let (grass, rivers, sea) = (g.below(40), g.pick(&[0, 5, 12, 25]), g.pick(&[0, 4, 15]));
    let (mut terrain, mut river, mut landmass) = (Vec::new(), Vec::new(), Vec::new());
    for i in 0..n {
        let roll = g.below(100);
        terrain.push(if roll < sea {
            10
        } else if roll < sea + grass {
            2
        } else {
            [0, 1, 3, 4, 5, 6][roll as usize % 6]
        });
        river.push(g.below(100) < rivers);
        landmass.push((1 + i % stored_w * bands / stored_w) as u8);
    }
    let blank = base.units.iter().find(|u| u.id != 0).unwrap().clone();
    w.units.clear();
    let (mut near, crowd): (Option<(i32, i32)>, _) = (None, g.below(3) == 0);
    let (across, down) = (2 * stored_w as i32, stored_h as i32);
    for civ in 0..8u8 {
        for _ in 0..g.pick(&[0, 1, 1, 1, 1, 2, 3]) {
            let mut y = g.below(stored_h as u32) as i32;
            let mut x = 2 * g.below(stored_w as u32) as i32 + y % 2;
            if let Some((nx, ny)) = near.filter(|_| crowd) {
                y = (ny + g.below(25) as i32 - 12).clamp(0, down - 1);
                x = (nx + g.below(25) as i32 - 12).clamp(0, across - 2) / 2 * 2 + y % 2;
            }
            near = Some((x, y));
            let live = g.below(12) != 0;
            let next = w.units.len() as u32 + 1;
            w.units.push(crate::Unit {
                id: if live { next } else { 0 },
                type_id: (w.ai_state.leader_ids[usize::from(civ)] % 3) as u8,
                owner: civ,
                x: x as u16,
                y: y as u16,
                stack_pos: 0,
                ..blank.clone()
            });
        }
    }
    w.cities.clear();
    w.wonders = [-1; 28];
    w.techs = [[0; 32]; 8];
    w.turn = 0;
    w.ai_state.scenario_flags = Some(0);
    w.ai_state.civ_flags = [0; 8];
    w.ai_state.reputation = [0; 8];
    w.ai_state.city_landmasses = [[0; 256]; 8];
    w.diplomacy = [[0; 8]; 8];
    w.research_settings = Default::default();
    w.research = std::array::from_fn(|_| tot_kit::ResearchState {
        acquired: 1,
        ..Default::default()
    });
    w.map = MapState {
        stored_w,
        stored_h,
        terrain,
        river,
        landmass,
        landmass_values: vec![0; 256],
        landmass_sizes: sizes,
        fertile_land: Vec::new(),
        site_bits: vec![0; n],
        fertility: vec![0; n],
        special: vec![false; n],
        road: vec![false; n],
        rail: vec![false; n],
        improvements: vec![0; n],
        visible: vec![0; n],
        known_improvements: std::array::from_fn(|_| vec![0; n]),
        owner: vec![15; n],
        resource_seed: 0,
        huts_enabled: false,
        other_seeds: Vec::new(),
    };
    let rand = g.next() << 15;
    let rand = CrtRand::new(rand | (g.next() & 0x7fff));
    (w, rand)
}

#[test]
fn native_start_balance_vectors() {
    let rules = tot_kit::parse_rules(RULES);
    let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
    let (mut all, mut second, mut learnt) = (0, 0, 0);
    for line in VECTORS.lines().filter(|l| !l.starts_with(['#', 'g'])) {
        let f: Vec<&str> = line.split(' ').collect();
        let (mut w, mut rng) = a_case(&base, f[0].parse().unwrap());
        let before = w.units.clone();
        let scores = w
            .start_scores()
            .map(|s| s.map_or(-1, |s| s.score).to_string());
        assert_eq!(scores.join(","), f[1], "{line}");
        w.balance_starts(&rules, &mut rng);
        let mut units: Vec<_> = w
            .units
            .iter()
            .enumerate()
            .filter(|(i, u)| u.id != 0 && before.get(*i).is_none_or(|old| old.id == 0))
            .map(|(_, u)| (u.owner, u.type_id, u.x, u.y))
            .collect();
        units.sort();
        let text: Vec<_> = units
            .iter()
            .map(|(c, t, x, y)| format!("{c},{t},{x},{y}"))
            .collect();
        let text = if text.is_empty() {
            "-".into()
        } else {
            text.join("+")
        };
        assert_eq!(text, f[2], "{line}");
        for (civ, known) in f[3].split(',').enumerate() {
            let known = u128::from_str_radix(known, 16).unwrap();
            assert_eq!(
                w.techs[civ],
                crate::tests_support::known(&known.to_le_bytes()),
                "{civ} {line}"
            );
            learnt += known.count_ones();
        }
        assert_eq!(rng.state().to_string(), f[4], "{line}");
        assert!(w.research.iter().all(|r| (r.acquired, r.target) == (1, -1)));
        second += units.len();
        all += 1;
    }
    assert!(
        all == 1200 && second > 1000 && learnt > 5000,
        "{second} {learnt}"
    );
}

fn game_rules() -> Rules {
    tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../tests/fixtures/campaign-rules.txt"),
        include_str!("../../tests/fixtures/builtin-settings.txt")
    ))
}

fn config(seed: u32, difficulty: u8) -> NewGameConfig {
    let mut config = NewGameConfig {
        gameplay_seed: seed,
        difficulty,
        ..Default::default()
    };
    config.world.seed = seed;
    config
}

/// The end of the original's new game with one person; its computer civs keep nothing there.
#[test]
fn native_start_gold_vectors() {
    let rules = game_rules();
    let mut all = 0;
    let mut starts = std::collections::HashMap::new();
    for line in VECTORS.lines().filter(|l| l.starts_with("gold")) {
        let f: Vec<&str> = line.split(' ').collect();
        let (difficulty, humans): (u8, u8) = (f[1].parse().unwrap(), f[2].parse().unwrap());
        let human = humans.trailing_zeros() as u8;
        if humans.count_ones() != 1 || !(1..=5).contains(&human) {
            continue;
        }
        let w = starts
            .entry((difficulty, human))
            .or_insert_with(|| generate_for(config(3, difficulty), &rules, Some(human)).unwrap());
        for (civ, row) in f[3].split('+').enumerate() {
            let native: Vec<i32> = row.split(',').map(|v| v.parse().unwrap()).collect();
            assert_eq!(w.treasury[civ], native[0], "{line}");
            if civ == usize::from(human) {
                let rates = [w.science_rates[civ], w.tax_rates[civ]];
                assert_eq!(rates.map(i32::from), native[1..], "{line}");
            }
        }
        all += 1;
    }
    assert!(all > 80, "{all}");
}

/// The rule in games as people start them: who is a person changes the unit and the gold, never the map,
/// the places or the leaders.
#[test]
fn new_games_even_out_their_starts() {
    let rules = game_rules();
    let units = |w: &WorldState, civ: usize| {
        let own = w.units.iter().filter(|u| usize::from(u.owner) == civ);
        own.count()
    };
    let known = |w: &WorldState, civ: usize| -> i32 {
        w.techs[civ].iter().map(|b| b.count_ones() as i32).sum()
    };
    let (mut advances, mut second) = (0, 0);
    for seed in 1..=6 {
        for (difficulty, human) in [(0, Some(1)), (2, None), (5, Some(2)), (5, None)] {
            let w = generate_for(config(seed, difficulty), &rules, human).unwrap();
            let all = generate_for(config(seed, difficulty), &rules, None).unwrap();
            let places = |w: &WorldState| -> Vec<_> {
                w.units[..5].iter().map(|u| (u.owner, u.x, u.y)).collect()
            };
            assert_eq!(places(&w), places(&all));
            assert_eq!(w.ai_state.leader_ids, all.ai_state.leader_ids);
            let scores = w.start_scores();
            let best = scores.iter().flatten().map(|s| s.score).max().unwrap();
            for civ in 1..=5 {
                let person = human == Some(civ as u8);
                let behind = best - scores[civ].unwrap().score;
                let hard = person && difficulty == 5;
                let helped = behind > 3 || hard;
                assert_eq!(units(&w, civ), 1 + usize::from(helped), "{seed} {civ}");
                let worth = i32::from(helped) * if hard { 1 } else { 3 };
                assert_eq!(known(&w, civ), (behind - worth).max(0), "{seed} {civ}");
                assert_eq!(
                    w.research[civ].acquired, 1,
                    "one advance counts from the start"
                );
                assert_eq!(w.treasury[civ], i32::from(person && difficulty == 0) * 50);
                advances += known(&w, civ);
                second += usize::from(helped && !hard);
            }
            assert_eq!(w.research[6].acquired, 0, "an empty slot");
        }
    }
    assert!(advances > 60 && second > 3, "{advances} {second}");
}

/// Rules without the tables of the original's choice (68 improvements, 21 leaders) teach nobody anything;
/// the units still come (engine policy).
#[test]
fn rules_without_the_choice_give_no_advances() {
    let text = include_str!("../../tests/fixtures/campaign-rules.txt");
    let text = text.replace("@ENDWONDER", "@NOWONDER");
    let w = generate_for(config(3, 5), &tot_kit::parse_rules(&text), Some(1)).unwrap();
    assert_eq!(w.techs, [[0; 32]; 8]);
    assert!(w.units.len() > 5);
}
