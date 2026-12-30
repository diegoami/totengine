use crate::campaign::{AiPolicy, Campaign};
use crate::native_ai::tests::{campaign, config, rules, rules_text, tally, with_types};
use crate::player::Order;

/// Only the opt-in caller asks, it waits for the retained city totals, and
/// one successful wrapper call changes the item and both count bytes once.
#[test]
fn production_call_commits_one_emergency_defender_and_its_queue_row() {
    let rules = rules();
    let mut world = crate::newgame::generate(config(3), &rules).unwrap();
    let owner = world.living_civs()[0];
    let unit = world.units.iter().find(|unit| unit.owner == owner).unwrap();
    let (x, y) = (unit.x, unit.y);
    let city = world.create_city(&rules, owner, x, y).unwrap();
    world.cities[city].building = 1;
    for slot in 0..world.units.len() {
        if world.units[slot].id != 0 && world.units[slot].owner == owner {
            world.remove_land_unit(slot);
        }
    }
    world.start_turn(&rules);
    let before = world.checksum();
    world.ask_production(&rules, city);
    assert_eq!(world.checksum(), before);
    assert!(world.native_ai.is_none());

    world.apply_order(&rules, None, owner, Order::UnitAi);
    let ai = world.native_ai.as_ref().unwrap();
    let without_totals = ai.tally.production_without_totals;
    assert_eq!(ai.tables[usize::from(owner)].building[..3], [0, 1, 0]);
    let before = world.checksum();
    world.ask_production(&rules, city);
    assert_eq!(world.checksum(), before);
    assert_eq!(
        world
            .native_ai
            .as_ref()
            .unwrap()
            .tally
            .production_without_totals,
        without_totals + 1
    );

    let totals = world.refresh_city_totals(&rules, city, false).unwrap();
    world.publish_production_totals(&rules, city, &totals);
    world.ask_production(&rules, city);
    let ai = world.native_ai.as_ref().unwrap();
    // At government 1 with no own units, the native early exit takes the
    // highest available non-ship defender. Guards (2) are the only one here.
    assert_eq!(world.cities[city].building, 2);
    assert_eq!(ai.tables[usize::from(owner)].building[..3], [0, 0, 1]);
    assert_eq!(ai.tally.production_choices, 1);
    assert_eq!(ai.tally.production_switches, 1);

    let made = world.spawn_unit(&rules, 2, owner, x, y).unwrap();
    let ai = world.native_ai.as_ref().unwrap();
    assert_eq!(ai.tables[usize::from(owner)].types[2], 1);
    assert_eq!(ai.tables[usize::from(owner)].military_units, 1);
    world.remove_land_unit(made);
    let ai = world.native_ai.as_ref().unwrap();
    let fresh = super::inputs::Facts::new(&world, &rules, ai, city, Default::default(), 0).unwrap();
    assert_eq!(fresh.inputs().active_unit_counts[usize::from(owner)][2], 0);
    assert_eq!(fresh.inputs().civs[usize::from(owner)].unit_count, 0);

    let other = world
        .living_civs()
        .into_iter()
        .find(|&civ| civ != owner)
        .unwrap();
    world.apply_order(&rules, None, other, Order::UnitAi);
    let theirs = world.native_ai.as_ref().unwrap().tables[usize::from(other)].building[2];
    world.transfer_city_counts(city, owner, other);
    let ai = world.native_ai.as_ref().unwrap();
    assert_eq!(ai.tables[usize::from(owner)].building[2], 0);
    assert_eq!(ai.tables[usize::from(other)].building[2], theirs + 1);
}

#[test]
fn production_call_continues_from_a_replayed_campaign_checkpoint() {
    let c = campaign(3, 24);
    assert!(tally(&c).production_choices > 0);
    assert!(tally(&c).production_switches > 0);
    assert!(!c.game.log().contains(" = prod-set"));
    let mut resumed = Campaign::restore(rules(), &c.checkpoint()).unwrap();
    resumed.advance(8).unwrap();
    let whole = campaign(3, 32);
    assert_eq!(resumed.checkpoint(), whole.checkpoint());
}

/// The replay of `docs/evidence/hungry-city-tile-vectors.txt` (`tools/hungry_city_tile_check.py`), from the Rules' terrain
/// table to the tile a computer's city gets.
#[test]
fn native_hungry_city_tile_vectors() {
    use crate::original_production::chooser::Queries;
    use crate::original_production::effects::{ring, RingInputs};
    use crate::original_production::situation::Scope;
    let mut base = crate::boot(&crate::tests_support::synthetic_save(), 1);
    base.units.clear();
    let mut lines = (0, 0);
    for line in include_str!("../../../../../docs/evidence/hungry-city-tile-vectors.txt")
        .lines()
        .filter(|l| !l.starts_with('#'))
    {
        let f: Vec<&str> = line.split(' ').collect();
        let row = |s: &str| -> Vec<i32> { s.split(',').map(|v| v.parse().unwrap()).collect() };
        let n = |k: usize| f[k].parse::<i32>().unwrap();
        // The abbreviations of the grounds in the results, 0 to 9.
        const GROUNDS: [&str; 10] = [
            "Drt", "Pln", "Grs", "For", "Hil", "Mou", "Tun", "Gla", "Swa", "Jun",
        ];
        let result = |v: i32| match v {
            -2 => "yes",
            -1 => "no",
            t => GROUNDS[t as usize],
        };
        let mut text = String::from("@TERRAIN\n");
        for t in f[10].split('+').map(row) {
            text += &format!(
                "Ground, 1,2, 1,1,1, {}, 1,{},{}, {}, 1,{},{}, no,no,\n",
                result(t[0]),
                t[1],
                t[2],
                result(t[3]),
                t[4],
                t[5]
            );
        }
        let rules = tot_kit::parse_rules(&text);
        let (mut w, at, civ) = (base.clone(), row(f[3]), n(0) as u8);
        w.human_mask = n(1) as u8;
        w.game_flags = if f[2] == "1" { 0x8010 } else { 0x10 };
        w.governments[usize::from(civ)] = n(8) as u8;
        w.techs[usize::from(civ)][0x46 / 8] = (n(9) as u8) << (0x46 % 8);
        let map = &mut w.map;
        (map.stored_w, map.stored_h, map.resource_seed) = (10, 20, n(4) as u16);
        for bytes in [
            &mut map.terrain,
            &mut map.improvements,
            &mut map.landmass,
            &mut map.visible,
            &mut map.site_bits,
            &mut map.fertility,
        ] {
            *bytes = vec![0; 200];
        }
        map.owner = vec![0x0f; 200];
        for bits in [
            &mut map.river,
            &mut map.special,
            &mut map.road,
            &mut map.rail,
        ] {
            *bits = vec![false; 200];
        }
        for t in f[11].split('+').map(row) {
            let i = map.stored_index(t[0] as u16, t[1] as u16).unwrap();
            map.terrain[i] = t[2] as u8 & 15;
            (map.special[i], map.river[i]) = (t[2] & 0x40 != 0, t[2] & 0x80 != 0);
            (map.improvements[i], map.visible[i]) = (t[3] as u8, t[4] as u8);
        }
        let mut city = w.cities[0].clone();
        (city.x, city.y, city.owner) = (at[0] as u16, at[1] as u16, u16::from(civ));
        (city.flags, city.map_id) = (n(7) as u32, 0);
        w.cities = vec![city];
        let ai = crate::native_ai::NativeAi::new(1);
        let stacks = super::queries::StackIndex::new(&w);
        let mut queries = super::queries::WorldQueries::new(&w, &rules, &ai, &stacks);
        let asked = queries.ring(0, civ);
        let out = ring(RingInputs {
            scope: Scope::default(),
            owner: civ,
            human_mask: w.human_mask,
            city_flags: w.cities[0].flags,
            food_surplus: n(5),
            settlers: n(6),
            nearest_port_distance: asked.nearest_port_distance,
            tiles: &asked.tiles,
        })
        .unwrap();
        let tile = out.gift.map_or("-".into(), |g| {
            let i = super::queries::ring_tile(&w, 0, g.ring_slot).unwrap();
            let y = i / 10;
            // Bits the tile has already are not new.
            let new = g.improvement_bits & !w.map.improvements[i];
            format!("{},{y},{new}", 2 * (i % 10) + y % 2)
        });
        assert_eq!(
            [out.food_surplus.to_string(), tile],
            [f[13], f[14]],
            "{line}"
        );
        lines = (lines.0 + 1, lines.1 + usize::from(out.gift.is_some()));
    }
    assert!(lines.0 == 1500 && lines.1 > 200, "{lines:?}");
}

/// Production asks for a leader's traits here alone; a character's temper stands in for them.
#[test]
fn a_character_builds_by_its_own_temper() {
    let rules = rules();
    let mut w = campaign(1, 1).game.world;
    let civ = usize::from(w.living_civs()[0]);
    let read = |w: &crate::WorldState| {
        let l = super::inputs::leader_of(w, &rules, civ);
        [l.aggression, l.expansion, l.civilization]
    };
    let leader = read(&w);
    let own = leader.map(|t| if t == 1 { -1 } else { t + 1 });
    let [a, e, c] = own;
    let sheet = format!("character-1\nscenario 0000000000000000\n{civ} temper {a} {e} {c}");
    w.cast = crate::character::Sheet::parse(&sheet).unwrap().cast;
    assert_eq!(read(&w), own);
    w.cast = Default::default();
    assert_eq!(read(&w), leader);
}

/// ToTPP's Rules have up to 127 unit types. A living unit of a type past the original's 80 had every city of every computer
/// civ refuse to choose anything (the American War of Independence, Napoleon I and others stood still by it). They are
/// ordered, built and counted like the others, also from number 99 on, which the original takes for "no answer".
#[test]
fn types_past_the_originals_are_built_and_counted() {
    // Only scenarios have so many: the world is made with the usual Rules.
    let mut game = Campaign::with_policy(config(3), rules(), AiPolicy::OriginalUnits1).unwrap();
    game.game.rules = with_types(110);
    for _ in 0..60 {
        game.game.play_turn();
    }
    let w = &game.game.world;
    let ai = w.native_ai.as_ref().unwrap();
    assert_eq!(ai.tally.production_refusals, 0);
    let further = |from: u8| {
        (w.units.iter())
            .filter(|u| u.id != 0 && u.type_id >= from)
            .count()
    };
    assert!(further(99) > 0);
    let counted = |from: usize| (ai.tables.iter()).any(|t| t.types[from..].iter().any(|&n| n > 0));
    assert!(counted(99));
}

/// ToTPP lets a scenario place units of 189 kinds, of which cities build the first 127 (Warring States), and count a move in
/// so many parts that an allowance passes 127 (Napoleon I). One such unit or kind kept every city from choosing.
#[test]
fn kinds_past_those_that_cities_build_stop_no_choice() {
    use crate::odd_rules::{useful_corrections, ODD_RULES};
    let game = campaign(3, 30);
    let civ = game.game.world.living_civs()[0];
    let own = |c: &crate::City| c.city_id != 0 && c.owner == u16::from(civ);
    let asked = |rules: &tot_kit::Rules, kind: Option<u8>, corrections| {
        let mut w = game.game.world.clone();
        w.corrections |= corrections;
        if let Some(kind) = kind {
            w.units
                .iter_mut()
                .find(|u| u.id != 0 && u.owner == civ)
                .unwrap()
                .type_id = kind;
        }
        let before = w.native_ai.as_ref().unwrap().tally.production_refusals;
        for city in (0..w.cities.len()).filter(|&city| own(&game.game.world.cities[city])) {
            w.ask_production(rules, city);
        }
        w.native_ai.unwrap().tally.production_refusals - before
    };
    let mut many = with_types(150);
    crate::odd_rules::keep_bounds(&mut many);
    assert_eq!(useful_corrections(&many), ODD_RULES);
    assert_eq!(asked(&many, None, 0), 0);
    assert_eq!(asked(&many, Some(140), 0), 1);
    assert_eq!(asked(&many, Some(140), ODD_RULES), 0);
    // A kind of no row at all is still refused.
    assert_eq!(asked(&many, Some(170), ODD_RULES), 1);

    let text = rules_text();
    let row = "@UNITS\n";
    let line = "Quick, nil, 0, 24., 0, 3a, 3d, 1h, 1f, 1, 0, 1, nil, 000000000000000\n";
    let mut quick = tot_kit::parse_rules(&text.replacen(row, &format!("{row}{line}"), 1));
    crate::odd_rules::keep_bounds(&mut quick);
    assert_eq!(useful_corrections(&quick), 0);
    quick.set_cosmic_row(0, 10);
    assert_eq!(useful_corrections(&quick), ODD_RULES);
    let faster = text.replacen(row, &format!("{row}{line}").replace("24.", "40."), 1);
    let mut fast = tot_kit::parse_rules(&faster);
    fast.set_cosmic_row(0, 10);
    assert_eq!(asked(&quick, None, 0), 1);
    assert_eq!(asked(&quick, None, ODD_RULES), 0);
    // And on the board: no more than a byte holds, 25 moves of 10 parts.
    let mut w = game.game.world.clone();
    let mut left = |bit| {
        w.corrections = crate::movement::ROAD_STEPS | bit;
        w.movement_allowance(&fast, 0, civ, 0)
    };
    assert_eq!((left(0), left(ODD_RULES)), (400, 250));
}

/// Once the Apollo Program stood and a civ knew what a ship's part takes, or somebody built one, no computer city chose
/// anything any more. The engine has no ships; everything else goes on.
#[test]
fn the_apollo_program_and_a_ships_part_stop_no_choice() {
    let mut game = campaign(3, 30);
    let w = &mut game.game.world;
    let civ = w.living_civs()[0];
    w.wonders[25] = w.cities.iter().position(|c| c.city_id != 0).unwrap() as i16;
    w.techs[usize::from(civ)] = [0xff; 32];
    let own = |c: &crate::City| c.city_id != 0 && c.owner == u16::from(civ);
    let city = w.cities.iter().position(own).unwrap();
    w.cities[city].building = -37;
    let choices = |game: &Campaign| {
        let t = &game.game.world.native_ai.as_ref().unwrap().tally;
        (t.production_refusals, t.production_choices)
    };
    let before = choices(&game);
    let rules = rules();
    let part = rules.improvement_prereq_raw(37).map(str::to_string);
    game.game.world.ask_production(&rules, city);
    let after = choices(&game);
    assert_eq!(after, (0, before.1 + 1), "{part:?}");
    assert!(!(-38..=-36).contains(&game.game.world.cities[city].building));
    // The race that the chooser is told of: none by option 0x80, one with Apollo, and the fear of a person who may win it.
    let race = |change: &dyn Fn(&mut crate::WorldState)| {
        let mut w = game.game.world.clone();
        change(&mut w);
        let ai = w.native_ai.as_ref().unwrap();
        let totals = ai.production.cities.totals_for_chooser().unwrap().totals;
        let facts = super::inputs::Facts::new(&w, &rules, ai, city, totals, 0).unwrap();
        facts.inputs().game.race
    };
    let person = |w: &mut crate::WorldState| {
        let other = (1..8).find(|&c| c != civ).unwrap();
        w.human_mask = 1 << other;
        w.techs[usize::from(other)] = [0xff; 32];
        (w.difficulty, w.game_flags) = (2, w.game_flags & !0x80);
    };
    assert_eq!(race(&|w| w.game_flags &= !0x80), 1);
    assert_eq!(race(&person), 2);
    let forbidden = |w: &mut crate::WorldState| {
        person(w);
        w.game_flags |= 0x80;
    };
    assert_eq!(race(&forbidden), 0);
    game.advance(20).unwrap();
    assert_eq!(choices(&game).0, 0);
    assert!(game
        .game
        .world
        .cities
        .iter()
        .all(|c| !(-38..=-36).contains(&c.building)));
}
