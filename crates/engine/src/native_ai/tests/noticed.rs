//! Who has noticed a unit (byte `+0x0b`): what the replays of whole visits do not reach.
use super::*;

/// Civs 2 and 4 are this policy's.
fn field(units: &[(u8, u8, u16, u16)]) -> (WorldState, Rules) {
    let (mut w, rules) = stage(units);
    let new = || Box::new(NativeAi::new(1));
    w.native_ai.get_or_insert_with(new).civs = 1 << 2 | 1 << 4;
    (w, rules)
}

#[test]
fn a_unit_stays_noticed_until_it_steps() {
    let (mut w, rules) = field(&[(GUARD, 2, 20, 10), (GUARD, 3, 24, 10)]);
    assert!(w.step_unit(&rules, 0, 22, 10).moved);
    assert_eq!(
        (w.noticed_by(&rules, 0), w.noticed_by(&rules, 1)),
        (1 << 3, 1 << 2)
    );
    // The other has gone.
    w.remove_land_unit(1);
    assert_eq!(w.noticed_by(&rules, 0), 1 << 3);
    w.units[0].moves_left = 3;
    assert!(w.step_unit(&rules, 0, 20, 10).moved);
    assert_eq!(w.noticed_by(&rules, 0), 0);
    // A unit that has the slot anew is another.
    w.set_noticed(0, 1 << 5);
    w.units[0].id = 900;
    assert_eq!(w.noticed_by(&rules, 0), 0);
}

#[test]
fn the_ground_a_step_leads_to_is_a_citys_or_a_units() {
    let (mut w, _) = field(&[(GUARD, 2, 20, 10), (GUARD, 3, 24, 10), (GUARD, 4, 28, 10)]);
    city_at(&mut w, (28, 10), 3);
    let bare = w.map.stored_index(10, 10).unwrap();
    w.map.owner[bare] = 3;
    let told = [(10, 10), (24, 10), (28, 10)].map(|(x, y)| w.ground_owner(x, y));
    assert_eq!(told, [None, Some(3), Some(3)]);
    let sea = w.map.stored_index(24, 10).unwrap();
    w.map.terrain[sea] = crate::movement::OCEAN_TERRAIN;
    assert_eq!(w.ground_owner(24, 10), None);
    w.set_noticed(0, 1 << 5);
    w.stepped_unnoticed(&[0], Some(3));
    assert_eq!(w.noticed_by(&rules(), 0), 1 << 3);
    w.stepped_unnoticed(&[0], Some(2));
    assert_eq!(w.noticed_by(&rules(), 0), 0, "its own civ does not count");
}

/// Without a civ of this policy, or with none but the person's lent to it, the byte is who sees the unit now.
#[test]
fn it_is_kept_where_the_policy_plays_a_civ() {
    let (mut w, _) = field(&[(GUARD, 2, 20, 10), (GUARD, 3, 22, 10)]);
    w.set_noticed(0, 1 << 5);
    assert_eq!(w.noticed_by(&rules(), 0), 1 << 5);
    w.native_ai.as_mut().unwrap().civs = 1 << 2;
    w.human_mask = 1 << 2;
    assert_eq!(w.noticed_by(&rules(), 0), 1 << 3);
    w.set_noticed(0, 0);
    w.human_mask = 0;
    assert_eq!(w.noticed_by(&rules(), 0), 1 << 5);
}

#[test]
fn a_person_refused_by_a_zone_notices_those_who_hold_it() {
    let units = [
        (GUARD, 3, 20, 10),
        (GUARD, 2, 22, 10),
        (GUARD, 4, 22, 12),
        (GUARD, 4, 20, 12),
        (GUARD, 4, 26, 10),
    ];
    let (mut w, rules) = field(&units);
    city_at(&mut w, (20, 12), 4);
    w.human_mask = 1 << 3;
    assert!(!w.step_unit(&rules, 0, 21, 11).moved);
    let noticed: Vec<u8> = (1..5).map(|u| w.noticed_by(&rules, u)).collect();
    // Not the one in the city, nor the one farther off.
    assert_eq!(noticed, [1 << 3, 1 << 3, 0, 0]);
}

#[test]
fn a_citys_end_shows_who_stood_in_it() {
    let units = [
        (GUARD, 2, 20, 10),
        (GUARD, 3, 23, 11),
        (GUARD, 4, 23, 9),
        // Out of a city's reach.
        (GUARD, 5, 24, 10),
        (GUARD, 0, 18, 10),
        (GUARD, 6, 17, 11),
    ];
    let (mut w, rules) = field(&units);
    city_at(&mut w, (20, 10), 2);
    // Behind water nobody looks.
    let sea = w.map.stored_index(17, 11).unwrap();
    w.map.terrain[sea] = crate::movement::OCEAN_TERRAIN;
    w.set_noticed(0, 1 << 7);
    assert!(w.destroy_surface_city(&rules, 0));
    assert_eq!(w.noticed_by(&rules, 0), 1 << 3 | 1 << 4 | 1 << 7);
    assert_eq!(w.noticed_by(&rules, 1), 0);
}

#[test]
fn an_envoy_sent_home_and_a_paratrooper_begin_anew() {
    let (mut w, rules) = field(&[(GUARD, 2, 20, 10), (DROPPER, 2, 20, 12)]);
    city_at(&mut w, (30, 10), 2);
    w.set_noticed(0, 1 << 5);
    w.expel_envoy(&rules, 3, 0);
    assert_eq!((tile_of(&w, 0), w.noticed_by(&rules, 0)), ((30, 10), 0));

    let (mut w, mut rules) = stage(&[(DROPPER, 2, 20, 10), (GUARD, 2, 20, 10)]);
    city_at(&mut w, (20, 10), 2);
    city_at(&mut w, (24, 12), 3);
    let rows = &mut rules.sections.get_mut("COSMIC").unwrap().rows;
    rows[crate::airdrop::COSMIC_PARADROP_RANGE][0] = "10".into();
    block(&mut w, &rules);
    w.set_noticed(0, 1 << 5);
    let t = turn(&mut w, &rules);
    assert_eq!(
        (t.drops, tile_of(&w, 0), w.noticed_by(&rules, 0)),
        (1, (24, 12), 0)
    );
}

#[test]
fn partisans_are_noticed_by_the_conqueror() {
    // The conqueror's own unit stands too far off to see them.
    let (mut w, rules) = field(&[(GUARD, 2, 4, 26)]);
    city_at(&mut w, (22, 10), 2);
    city_at(&mut w, (36, 10), 3);
    for city in &mut w.cities {
        (city.size, city.original_owner) = (14, 4);
    }
    w.cities[1].city_id = 901;
    (w.governments[2], w.governments[3]) = (1, 6);
    for id in [0xfusize, 0x11, 0x23] {
        w.techs[3][id / 8] |= 1 << (id % 8);
    }
    w.refresh_city_statistics();
    // The city does not see them either: not beside it, on ground its civ has not explored.
    w.map.visible.fill(!(1 << 2));
    for (dx, dy) in crate::movement::NEIGHBOURS {
        let (x, y) = w.offset_tile(22, 10, dx, dy).unwrap();
        let tile = w.map.stored_index(x, y).unwrap();
        w.map.terrain[tile] = crate::movement::OCEAN_TERRAIN;
    }
    w.raise_partisans(&rules, 0, 2, 3, false, 0);
    let raised: Vec<usize> = (0..w.units.len())
        .filter(|&u| w.units[u].id != 0 && w.units[u].owner == 3)
        .collect();
    assert!(!raised.is_empty());
    for u in raised {
        assert_eq!(w.noticed_by(&rules, u), 1 << 2, "{u}");
    }
}

/// `0x54d644`: no attack, no step onto anybody's units, friend's or not; an armed one spends its move before them.
#[test]
fn a_settler_is_turned_back_by_an_ally_and_an_envoy() {
    for (kind, theirs, spent) in [(SETTLER, WALL, false), (GUARD, WALL, true)] {
        let (mut w, rules) = field(&[(kind, 2, 20, 10), (theirs, 3, 22, 10)]);
        (w.diplomacy[2][3], w.diplomacy[3][2]) = (0x2009, 0x2009);
        let left = w.units[0].moves_left;
        w.take_step(&rules, None, 2, 0, 1);
        assert_eq!(tile_of(&w, 0), (20, 10));
        assert_eq!(
            (w.units[0].moves_left < left, w.memory_of(0).wait),
            (spent, u8::from(!spent)),
            "{kind}"
        );
    }
    // An envoy in the mover's own country is sent home by who can fight, not by a settler.
    for (kind, home) in [(SETTLER, false), (GUARD, true)] {
        let (mut w, mut rules) = field(&[(kind, 2, 20, 10), (DROPPER, 3, 22, 10)]);
        // The role column makes an envoy of the second.
        rules.sections.get_mut("UNITS").unwrap().rows[usize::from(DROPPER)][11] = "6".into();
        assert_eq!(rules.unit_role(usize::from(DROPPER)), Some(6));
        city_at(&mut w, (20, 14), 2);
        city_at(&mut w, (36, 14), 3);
        (w.diplomacy[2][3], w.diplomacy[3][2]) = (0x2005, 0x2005);
        w.take_step(&rules, None, 2, 0, 1);
        assert_eq!(
            tile_of(&w, 1),
            if home { (36, 14) } else { (22, 10) },
            "{kind}"
        );
    }
}

#[test]
fn a_taken_citys_old_owner_has_noticed_the_taker() {
    let (mut w, rules) = field(&[(GUARD, 2, 20, 10)]);
    city_at(&mut w, (22, 10), 3);
    city_at(&mut w, (36, 14), 3);
    w.refresh_city_statistics();
    w.occupy_city(&rules, None, 0, 0).unwrap();
    assert_eq!(
        (tile_of(&w, 0), w.noticed_by(&rules, 0)),
        ((22, 10), 1 << 3)
    );
}
