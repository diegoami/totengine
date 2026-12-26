//! Replays of `tools/civ_pass_check.py`.
use super::*;
use crate::rng::GameRng;
use std::collections::HashMap;

type Fields<'a> = HashMap<&'a str, &'a str>;

/// The landmasses the vectors give values for.
const LANDS: [usize; 4] = [1, 2, 254, 255];

fn contexts(
    kind: &str,
) -> impl Iterator<Item = (&'static str, Fields<'static>, Fields<'static>)> + '_ {
    let fields = |text: &'static str| -> Fields<'static> {
        text.split(' ').filter_map(|f| f.split_once('=')).collect()
    };
    include_str!("../../../../../docs/evidence/civ-pass-vectors.txt")
        .lines()
        .filter(move |l| l.split(' ').next() == Some(kind))
        .map(move |l| {
            let (input, output) = l.split_once(" -> ").unwrap();
            (l, fields(input), fields(output))
        })
}

fn num(f: &Fields, key: &str) -> i64 {
    f[key].parse().unwrap()
}

fn list(text: &str) -> Vec<i128> {
    text.split(',').map(|v| v.parse().unwrap()).collect()
}

fn rows(text: &str) -> Vec<Vec<i128>> {
    text.split('+').filter(|r| *r != "-").map(list).collect()
}

fn array<T: TryFrom<i128>>(f: &Fields, key: &str) -> [T; 8]
where
    T::Error: std::fmt::Debug,
{
    let v = list(f[key]);
    std::array::from_fn(|i| T::try_from(v[i]).unwrap())
}

fn rules() -> Rules {
    tot_kit::parse_rules(include_str!(
        "../../../../../docs/evidence/civ-pass-rules.txt"
    ))
}

fn boot() -> WorldState {
    crate::boot(&crate::tests_support::synthetic_save(), 1)
}

/// What every context has: the civs, and wonders in cities of theirs.
fn world(base: &WorldState, f: &Fields) -> WorldState {
    let mut w = base.clone();
    w.human_mask = num(f, "humans") as u8;
    w.difficulty = num(f, "difficulty") as u8;
    w.turn = num(f, "turn") as i16;
    w.game_mode = 0;
    w.game_flags = num(f, "game") as u16;
    w.research_settings = Default::default();
    w.research_settings.flags = num(f, "options") as u16;
    w.research_settings.advance_count = 90;
    w.research_settings.reference_civ = num(f, "leading") as u8;
    w.governments = array(f, "governments");
    w.ai_state.leader_ids = array(f, "leaders");
    w.ai_state.scenario_flags = Some(0);
    w.ai_state.civ_word_1c = array(f, "incited");
    w.ai_state.civ_flags = array(f, "flags");
    w.ai_state.power_ranks = array(f, "ranks");
    w.ai_state.alive_mask = 0xff;
    w.power_order[7] = num(f, "top") as u8;
    w.treasury = array(f, "treasury");
    (w.science_rates, w.tax_rates) = (array(f, "science"), array(f, "tax"));
    w.diplomacy = [[0; 8]; 8];
    let techs: Vec<_> = f["techs"]
        .split(',')
        .map(|v| u128::from_str_radix(v, 16).unwrap())
        .collect();
    let me = num(f, "civ") as usize;
    let acquired: [u8; 8] = array(f, "acquired");
    let mut ai = NativeAi::new(1);
    for c in 0..8 {
        w.techs[c] = techs[c].to_le_bytes()[..13].try_into().unwrap();
        w.research[c] = Default::default();
        (w.research[c].acquired, w.research[c].target) = (acquired[c], -1);
        w.ai_state.city_landmasses[c] = [0; 256];
        w.ai_state.landmass_flags[c] = [0; 256];
        ai.tables[c].policy = [5; 256];
        let lands = rows(f["lands"]);
        for (i, land) in LANDS.into_iter().enumerate() {
            if lands.len() == 8 {
                w.ai_state.city_landmasses[c][land] = lands[c][i] as u8;
            } else if c == me {
                w.ai_state.city_landmasses[c][land] = lands[0][i] as u8;
            }
            if c == me {
                w.ai_state.landmass_flags[c][land] = list(f["marks"])[i] as u8;
                ai.tables[c].policy[land] = list(f["policy"])[i] as u8;
            }
        }
        for (kind, count) in ENVOYS.into_iter().zip(list(f["envoys"])) {
            ai.tables[c].types[kind] = count as u8;
        }
    }
    let words = list(f["liked"]);
    ai.passes[me].liked = std::array::from_fn(|g| words[g] as i16);
    w.native_ai = Some(Box::new(ai));
    let wonders = list(f["wonders"]);
    w.wonders = std::array::from_fn(|i| wonders[i] as i16);
    let blank = w.cities[0].clone();
    w.units.clear();
    // One city for each civ, unless the context has its own.
    w.cities = (0..8)
        .map(|c| {
            let mut city = blank.clone();
            (city.city_id, city.map_id) = (1 + c as u32, 0);
            (city.owner, city.size) = (c, 1);
            city
        })
        .collect();
    w
}

/// The map, cities and units of a `city` or `whole` context.
fn mapped(base: &WorldState, f: &Fields) -> WorldState {
    let mut w = world(base, f);
    if f["flat"] == "1" {
        w.game_flags |= 0x8000;
    }
    (w.seed_word, w.warming) = (0, crate::pollution::Warming::new(1));
    w.combat_rng = crate::combat::CrtRand::new(num(f, "seed") as u32);
    let (stored_w, stored_h) = (10, 16);
    let n = stored_w * stored_h;
    let hex = |k: usize, d: usize| u8::from_str_radix(&f["tiles"][k..k + d], 16).unwrap();
    let improvements: Vec<u8> = (0..n).map(|i| hex(4 * i + 1, 2)).collect();
    let mut owner = vec![15; n];
    let blank = w.cities[0].clone();
    w.cities = rows(f["cities"])
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let mut city = blank.clone();
            (city.city_id, city.map_id) = (1 + i as u32, 0);
            (city.x, city.y) = (v[0] as u16, v[1] as u16);
            (city.owner, city.size, city.flags) = (v[2] as u16, v[3] as u16, v[4] as u32);
            city.buildings = std::array::from_fn(|k| (v[5] >> (8 * k)) as u8);
            (city.building, city.worked, city.specialists) = (v[6] as i8, 1 << 20, 0);
            (city.food_box, city.shield_box, city.route_count) = (0, 0, 0);
            owner[v[1] as usize * stored_w + v[0] as usize / 2] = v[2] as u8;
            city
        })
        .collect();
    let blank = base.units.iter().find(|u| u.id != 0).unwrap();
    w.units = rows(f["units"])
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let mut unit = blank.clone();
            (unit.id, unit.stack_pos, unit.orders) = (1 + i as u32, i as u16, 0xff);
            (unit.type_id, unit.owner, unit.home) = (v[0] as u8, v[1] as u8, v[2] as u8);
            (unit.x, unit.y) = (v[3] as u16, v[4] as u16);
            (unit.goto, unit.carrier, unit.damage) = (None, None, 0);
            unit
        })
        .collect();
    w.map = crate::MapState {
        stored_w,
        stored_h,
        terrain: (0..n).map(|i| hex(4 * i, 1)).collect(),
        landmass: vec![1; n],
        landmass_values: vec![100; 256],
        landmass_sizes: Vec::new(),
        fertile_land: Vec::new(),
        site_bits: vec![0; n],
        fertility: vec![0; n],
        special: vec![true; n],
        river: vec![false; n],
        road: improvements.iter().map(|b| b & 0x10 != 0).collect(),
        rail: improvements.iter().map(|b| b & 0x20 != 0).collect(),
        improvements,
        visible: (0..n)
            .map(|i| [0xff, 0xfd, 0xfb, 0][usize::from(hex(4 * i + 3, 1))])
            .collect(),
        known_improvements: std::array::from_fn(|_| vec![0; n]),
        owner,
        resource_seed: 0,
        huts_enabled: false,
    };
    w
}

fn liked(w: &WorldState, civ: usize) -> Vec<i128> {
    let words = w.native_ai.as_ref().unwrap().passes[civ].liked;
    words.map(i128::from).to_vec()
}

#[test]
fn native_civ_pass_city_vectors() {
    let (base, rules) = (boot(), rules());
    let (mut wrong, mut all, mut moods) = (Vec::new(), 0, [0; 3]);
    for (line, f, o) in contexts("city") {
        let mut w = mapped(&base, &f);
        let city = num(&f, "city") as usize;
        let civ = usize::from(w.cities[city].owner);
        w.run_city_phase(&rules, city, &mut Default::default())
            .unwrap();
        let mut marks = 0;
        if num(&o, "balance") == 0 && num(&o, "size") > 5 {
            marks |= BALANCED;
        }
        if o["disorder"] == "1" {
            marks |= DISORDER;
        }
        let pass = w.native_ai.as_ref().unwrap().passes[civ];
        if liked(&w, civ) != list(o["liked"]) || pass.moods != marks {
            wrong.push(format!(
                "{:?} {} native {} {marks} from {:?} government {} {}",
                liked(&w, civ),
                pass.moods,
                o["liked"],
                f["liked"],
                list(f["governments"])[civ],
                &line[..300]
            ));
        }
        moods[usize::from(marks).min(2)] += 1;
        all += 1;
    }
    assert!(
        wrong.is_empty(),
        "{} of {all}\n{}",
        wrong.len(),
        wrong[..wrong.len().min(12)].join("\n")
    );
    assert!(all == 1000 && moods.iter().all(|&n| n > 70), "{moods:?}");
}

#[test]
fn native_civ_pass_whole_vectors() {
    let (base, rules) = (boot(), rules());
    let (mut all, mut computers) = (0, 0);
    for (line, f, o) in contexts("whole") {
        let mut w = mapped(&base, &f);
        let civ = num(&f, "civ") as u8;
        let c = usize::from(civ);
        w.begin_production_round(civ);
        let mut routes = Default::default();
        for k in (0..w.cities.len()).rev() {
            if w.cities[k].owner == u16::from(civ) {
                w.run_city_phase(&rules, k, &mut routes);
            }
        }
        w.native_ai.as_mut().unwrap().civs = 0xff;
        w.finish_civ_pass(&rules, civ);
        assert_eq!(liked(&w, c), list(o["liked"]), "{line}");
        let rates = (w.science_rates[c], w.tax_rates[c]);
        let native = (num(&o, "science") as u8, num(&o, "tax") as u8);
        assert_eq!(rates, native, "{line}");
        computers += usize::from(!w.is_human(civ));
        all += 1;
    }
    assert!(all == 1000 && computers > 500, "{computers}");
}

#[test]
fn native_civ_pass_close_vectors() {
    let (base, rules) = (boot(), rules());
    let (mut all, mut computers) = (0, 0);
    for (line, f, o) in contexts("close") {
        let mut w = world(&base, &f);
        let civ = num(&f, "civ") as u8;
        let c = usize::from(civ);
        let ai = w.native_ai.as_mut().unwrap();
        (ai.civs, ai.passes[c].moods) = (0xff, num(&f, "moods") as u8);
        w.finish_civ_pass(&rules, civ);
        assert_eq!(liked(&w, c), list(o["liked"]), "{line}");
        let rates = (w.science_rates[c], w.tax_rates[c]);
        let native = (num(&o, "science") as u8, num(&o, "tax") as u8);
        assert_eq!(rates, native, "{line}");
        computers += usize::from(!w.is_human(civ));
        all += 1;
    }
    assert!(all == 2000 && computers > 1000, "{computers}");
}

#[test]
fn native_computer_government_vectors() {
    let (base, rules) = (boot(), rules());
    let (mut all, mut changed, mut told) = (0, 0, 0);
    for (line, f, o) in contexts("government") {
        let mut w = world(&base, &f);
        let civ = num(&f, "civ") as u8;
        let c = usize::from(civ);
        for (k, row) in rows(f["treaties"]).iter().enumerate() {
            w.diplomacy[k] = std::array::from_fn(|i| row[i] as u32);
        }
        let before = (w.governments[c], w.tax_rates[c]);
        let viewer = num(&f, "viewer") as u8;
        match num(&f, "to") {
            -1 => w.computer_government_step(&rules, civ, viewer),
            to => {
                w.change_computer_government(&rules, civ, to as u8, viewer);
            }
        }
        let now = (w.governments[c], w.tax_rates[c]);
        let native = (num(&o, "government") as u8, num(&o, "tax") as u8);
        assert_eq!(now, native, "{line}");
        let flags = i64::from(w.ai_state.civ_flags[c]);
        assert_eq!(flags, num(&o, "flags"), "{line}");
        let column: Vec<_> = w.diplomacy.iter().map(|r| i128::from(r[c])).collect();
        assert_eq!(column, list(o["column"]), "{line}");
        changed += usize::from(now.0 != before.0);
        told += usize::from(now.1 != before.1);
        all += 1;
    }
    assert!(
        all == 1000 && changed > 200 && told > 200,
        "{changed} {told}"
    );
}

/// The state from which the block's own generator hands `seed` to the choice.
fn before(seed: u32) -> u32 {
    let mut inverse = 1u32;
    for _ in 0..5 {
        inverse = inverse.wrapping_mul(2u32.wrapping_sub(1664525u32.wrapping_mul(inverse)));
    }
    seed.wrapping_sub(1013904223).wrapping_mul(inverse)
}

#[test]
fn native_computer_research_vectors() {
    let (base, rules) = (boot(), rules());
    let (mut all, mut found, mut chosen, mut twice) = (0, 0, 0, 0);
    for (line, f, o) in contexts("research") {
        let mut w = world(&base, &f);
        let civ = num(&f, "civ") as u8;
        let c = usize::from(civ);
        for (city, v) in w.cities.iter_mut().zip(rows(f["cities"])) {
            (city.owner, city.size) = (v[0] as u16, v[1] as u16);
        }
        w.diplomacy[c] = array(&f, "treaties");
        w.ai_state.reputation = array(&f, "reputations");
        w.research[c].target = num(&f, "target") as i16;
        w.research[c].progress = num(&f, "progress") as i16;
        let ai = w.native_ai.as_mut().unwrap();
        ai.civs = 0xff;
        ai.tables[c].ships = num(&f, "ships") as u16;
        ai.rng.set_state(before(num(&f, "seed") as u32));
        let discovery = w.add_research(&rules, civ, num(&f, "received") as i32);
        let research = w.research[c];
        assert_eq!(i64::from(research.target), num(&o, "target"), "{line}");
        assert_eq!(i64::from(research.progress), num(&o, "progress"), "{line}");
        let flags = i64::from(w.ai_state.civ_flags[c]);
        assert_eq!(flags, num(&o, "flags"), "{line}");
        let techs: Vec<_> = o["techs"]
            .split(',')
            .map(|v| u128::from_str_radix(v, 16).unwrap())
            .collect();
        for (civ, known) in techs.into_iter().enumerate() {
            assert_eq!(w.techs[civ], known.to_le_bytes()[..13], "{line}");
        }
        twice += usize::from(o["granted"].contains(','));
        found += usize::from(discovery.is_some());
        chosen += usize::from(num(&f, "target") < 0 && research.target >= 0);
        all += 1;
    }
    assert!(
        all == 1000 && found > 100 && chosen > 300 && twice > 20,
        "{found} {chosen} {twice}"
    );
}
