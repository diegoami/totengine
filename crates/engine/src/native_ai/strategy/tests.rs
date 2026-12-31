//! The call of the strategy pass: the native contexts through it, what it may touch and for whom, what it counts,
//! and what the round's close leaves of it.
use super::*;
use crate::ai_ferry::AiSlot;
use crate::goto::GOTO;
use crate::native_ai::tests::{
    campaign, city_at, improve, stage, stage_rules, tally, turn, DROPPER, GUARD, MISSILE, RIDER,
    SETTLER, WALL,
};
use crate::native_ai::{Tally, FORTIFY};
use crate::strategy_missions::tests::replay;
use crate::unit_orders::{FORTIFIED, FORTIFYING, NONE, SENTRY};

/// The 1,000 native contexts of the whole routine `0x505df1`, through the engine's own call.
#[test]
fn the_native_pass_runs_through_the_engines_call() {
    let seen = replay("whole");
    assert_eq!(seen.cases, 1000);
    assert!(seen.moved > 10 && seen.sent > 200, "{seen:?}");
}

/// The block of a stage whose civ 2 is about to move.
fn pass(w: &mut WorldState, rules: &Rules) -> Tally {
    w.begin_native_units(rules, 2);
    w.native_ai.as_ref().unwrap().tally
}

/// The staged units have looked about, so that those who see one have noticed it.
fn all_look(w: &mut WorldState) {
    let new = || Box::new(NativeAi::new(1));
    w.native_ai.get_or_insert_with(new).civs |= 1 << 2;
    for slot in 0..w.units.len() {
        w.set_noticed(slot, w.watchers(&tot_kit::parse_rules(""), slot));
    }
}

fn notes(w: &WorldState, civ: usize) -> Vec<(i16, i16, i8, i8)> {
    let notes = w.native_ai.as_ref().unwrap().tables[civ].notes;
    let held = notes.iter().filter(|n| n.kind >= 0);
    held.map(|n| (n.x, n.y, n.kind, n.value)).collect()
}

/// A person's civ and the barbarians: their tables and notes are worked out, nothing else of theirs moves. The
/// original would wake the person's sleeper at sea, mark, send the automated unit and clear the city flags.
#[test]
fn a_persons_civ_and_the_barbarians_get_tables_and_nothing_else() {
    let (mut w, rules) = stage(&[
        (RIDER, 2, 4, 4),
        (RIDER, 3, 20, 10),
        (GUARD, 3, 22, 10),
        (SETTLER, 3, 24, 10),
        (WALL, 0, 30, 20),
        (RIDER, 0, 32, 20),
    ]);
    city_at(&mut w, (4, 4), 2);
    city_at(&mut w, (28, 10), 3);
    city_at(&mut w, (34, 20), 0);
    w.human_mask = 1 << 3;
    for city in &mut w.cities {
        (city.flags, city.known_to) = (0x600, 0xff);
    }
    let sea = w.map.stored_index(24, 10).unwrap();
    w.map.terrain[sea] = 10;
    // An automated guard leaves its fortress for the empty city, and asks for another in its place; the
    // city's stored unit bit is stale.
    w.units[2].automated = true;
    improve(&mut w, (22, 10), 0x40);
    improve(&mut w, (28, 10), 1);
    w.units[4].orders = SENTRY;
    w.units[5].orders = 0x11;
    // The turn of civ 3's choice of a government, were it a computer's.
    w.turn = 21;
    let before = w.clone();
    pass(&mut w, &rules);

    let ai = w.native_ai.as_ref().unwrap();
    for (civ, military, size) in [(3, 2, 4), (0, 2, 4)] {
        let t = &ai.tables[civ];
        assert_eq!((t.military[1], t.sizes[1]), (military, size), "civ {civ}");
    }
    assert_eq!(
        (ai.tables[3].types[usize::from(GUARD)], ai.tables[3].units),
        (1, 3)
    );
    // Its empty city, a note a pass old; the barbarians' too.
    assert!(
        notes(&w, 3).contains(&(28, 10, 1, -5)),
        "{:?}",
        notes(&w, 3)
    );
    assert!(
        notes(&w, 0).contains(&(34, 20, 1, -5)),
        "{:?}",
        notes(&w, 0)
    );
    let asked = ai.plans[3].notes.iter().filter(|n| n.kind >= 0);
    let asked: Vec<_> = asked.map(|n| (n.x, n.y, n.kind, n.value)).collect();
    assert_eq!(asked, [(22, 10, 1, 2)]);
    assert_eq!(ai.tally.passes, 1, "only the civ's own pass counts");

    // Everything of theirs is as it was.
    for (u, old) in w.units.iter().zip(&before.units).skip(1) {
        assert_eq!(format!("{u:?}"), format!("{old:?}"));
    }
    for (c, old) in w.cities.iter().zip(&before.cities).skip(1) {
        assert_eq!(format!("{c:?}"), format!("{old:?}"));
    }
    assert_eq!(w.units.len(), before.units.len());
    assert_eq!(
        (w.governments, w.diplomacy),
        (before.governments, before.diplomacy)
    );
    assert_eq!(w.map.owner, before.map.owner);
    assert_eq!(w.map.improvements, before.map.improvements);
    for civ in [0, 3] {
        assert_eq!(w.city_counts[civ], before.city_counts[civ]);
        let (now, then) = (&w.ai_state, &before.ai_state);
        assert_eq!(now.population[civ], then.population[civ]);
        assert_eq!(now.city_landmasses[civ], then.city_landmasses[civ]);
        assert_eq!(now.landmass_flags[civ], then.landmass_flags[civ]);
        assert_eq!(now.civ_flags[civ], then.civ_flags[civ]);
        // Nor is the block told of their units.
        let ai = w.native_ai.as_ref().unwrap();
        assert!(ai
            .units
            .iter()
            .skip(1)
            .all(|m| m.flags == 0 && m.mission == 0x58));
    }
    // The computer's own city flags went.
    assert_eq!(w.cities[0].flags & 0x600, 0x200);
}

/// The tables of those without a pass of their own are worked out once a turn, before the first pass.
#[test]
fn the_others_tables_are_worked_out_once_a_turn() {
    let (mut w, rules) = stage(&[(RIDER, 2, 4, 4), (RIDER, 3, 20, 10), (RIDER, 4, 30, 20)]);
    w.human_mask = 1 << 3;
    let riders = |w: &WorldState| {
        let ai = w.native_ai.as_ref().unwrap();
        ai.tables[3].types[usize::from(RIDER)]
    };
    w.begin_native_units(&rules, 2);
    assert_eq!(riders(&w), 1);
    let more = w.units[1].clone();
    w.units.push(crate::Unit { id: 200, ..more });
    w.begin_native_units(&rules, 4);
    assert_eq!(riders(&w), 1, "the same turn");
    // The policy of the land saw the person's units: it is not empty of them.
    let ai = w.native_ai.as_ref().unwrap();
    assert_eq!(ai.tables[4].policy[1], crate::strategy_tables::ATTACK);
    assert_eq!(w.ai_state.landmass_flags[4][1] & 4, 4);
    w.turn += 1;
    w.begin_native_units(&rules, 2);
    assert_eq!(riders(&w), 2, "the next turn");
}

/// The pass gives orders to every kind; those of the kinds `builtin-1` orders are put back.
#[test]
fn only_the_covered_kinds_keep_the_passs_orders() {
    let (mut w, mut rules) = stage(&[
        (GUARD, 2, 20, 10),
        (SETTLER, 2, 22, 12),
        (GUARD, 2, 24, 14),
        (SETTLER, 2, 26, 16),
        (MISSILE, 2, 28, 16),
        (MISSILE, 2, 30, 16),
    ]);
    // Let the strategy pass clear this fallback type's orders before the driver puts them back.
    let fallback = &mut rules.sections.get_mut("UNITS").unwrap().rows[usize::from(MISSILE)];
    fallback[5] = "2".into();
    fallback[11] = "3".into();
    assert!(!WorldState::native_kind(&rules, MISSILE));
    city_at(&mut w, (30, 10), 2);
    // A stored unit bit that is stale: nobody is in the city.
    improve(&mut w, (30, 10), 1);
    for (u, orders) in [
        (0, 0x11),
        (1, 0x11),
        (2, SENTRY),
        (3, SENTRY),
        (4, 0x11),
        (5, SENTRY),
    ] {
        w.units[u].orders = orders;
    }
    w.units[5].goto = Some((9, 9));
    pass(&mut w, &rules);
    // The guards wake and go to the empty city's note.
    for u in [0, 2] {
        let unit = &w.units[u];
        assert_eq!((unit.orders, unit.goto), (GOTO, Some((30, 10))), "{u}");
        assert_eq!(w.memory_of(u).mission, 0x31);
    }
    assert_eq!([1, 3].map(|u| w.units[u].orders), [NONE, NONE]);
    assert_eq!(
        [4, 5].map(|u| (w.units[u].orders, w.units[u].goto)),
        [(0x11, None), (SENTRY, Some((9, 9)))]
    );
    // Both native Settlers keep their Go To orders from the founding note.
    w.units[1].orders = NONE;
    w.native_ai.as_mut().unwrap().tables[2].notes[47] = AiSlot {
        x: 24,
        y: 12,
        map: 0,
        kind: 0x15,
        value: 5,
    };
    let before = w.native_ai.as_ref().unwrap().tally.sent;
    w.turn += 1;
    for u in [0, 2] {
        w.units[u].orders = SENTRY;
        w.units[u].goto = None;
        let sea = w.map.stored_index(w.units[u].x, w.units[u].y).unwrap();
        w.map.terrain[sea] = 10;
    }
    let t = pass(&mut w, &rules);
    assert_eq!(t.sent, before + 2, "both settlers");
    assert_eq!((w.units[1].orders, w.units[1].goto), (GOTO, Some((24, 12))));
}

/// The native pass wakes a land unit in port. The fallback keeps it asleep while the ship lives.
#[test]
fn a_settler_wakes_when_its_ship_is_disbanded() {
    for (old, native, orders) in [
        (true, false, NONE),
        (false, false, SENTRY),
        (true, true, NONE),
        (false, true, NONE),
    ] {
        let (mut w, mut rules) = stage(&[(RIDER, 2, 20, 10), (SETTLER, 2, 20, 10)]);
        city_at(&mut w, (20, 10), 2);
        if old {
            past(&mut w, &mut rules);
        }
        let rows = &mut rules.sections.get_mut("UNITS").unwrap().rows;
        if !native {
            rows[usize::from(SETTLER)][11] = "8".into();
        }
        let row = &mut rows[usize::from(RIDER)];
        (row[2], row[10], row[11]) = ("2".into(), "2".into(), "4".into());
        (w.units[1].orders, w.units[1].carrier) = (SENTRY, Some(0));
        let t = pass(&mut w, &rules);
        assert_eq!(t.disbanded, u64::from(old));
        // The ship's slot is read for a sleeper only.
        assert_eq!((w.units[1].orders, w.units[1].carrier), (orders, Some(0)));
    }
}

/// Paratroopers brought up to a city from which they reach an empty one: counted, their movement spent, and
/// so no note of the same pass sends them.
#[test]
fn a_paratrooper_is_brought_up() {
    let (mut w, mut rules) = stage(&[(DROPPER, 2, 32, 10), (GUARD, 3, 28, 10)]);
    for (at, owner) in [((20, 10), 3), ((26, 10), 2), ((32, 10), 2)] {
        city_at(&mut w, at, owner);
    }
    let sections = &mut rules.sections;
    sections.get_mut("COSMIC").unwrap().rows[crate::airdrop::COSMIC_PARADROP_RANGE][0] = "4".into();
    // Role 2: the one a note of a hurt ship sends.
    sections.get_mut("UNITS").unwrap().rows[usize::from(DROPPER)][11] = "2".into();
    let sea = w.map.stored_index(28, 10).unwrap();
    w.map.terrain[sea] = 10;
    w.units[1].damage = 15;
    pass(&mut w, &rules);
    assert_eq!(w.units[0].x, 32, "none counted in the pass before");
    w.turn += 1;
    let ai = w.native_ai.as_mut().unwrap();
    ai.tally = Tally::default();
    ai.tables[2].types[13] = 1;
    let t = pass(&mut w, &rules);
    assert_eq!((w.units[0].x, w.units[0].moves_left), (26, 0));
    assert_eq!((t.brought_up, t.sent), (1, 0));
}

/// The leader's bent for expansion decides whether a settler with a home is a founder.
#[test]
fn the_leaders_bent_reaches_the_pass() {
    for (bent, mark) in [("-1", 0x200), ("0", 0)] {
        let (mut w, mut rules) = stage(&[(SETTLER, 2, 10, 20)]);
        city_at(&mut w, (30, 10), 2);
        w.units[0].home = 0;
        w.ai_state.leader_ids[2] = 4;
        rules.sections.get_mut("LEADERS").unwrap().rows[4][8] = bent.into();
        pass(&mut w, &rules);
        w.turn += 1;
        w.ai_state.city_landmasses[2][1] = 2;
        w.native_ai.as_mut().unwrap().tables[2].notes[47] = AiSlot {
            x: 24,
            y: 12,
            map: 0,
            kind: 0x15,
            value: 5,
        };
        pass(&mut w, &rules);
        assert_eq!(w.memory_of(0).flags & 0x200, mark, "{bent}");
    }
}

/// Word `+6`, bit `0x100`: a garrison that takes post one turn stands Fortified the next (known weakness
/// of slice E1).
#[test]
fn a_garrison_becomes_fortified() {
    let (mut w, rules) = stage(&[(GUARD, 2, 20, 10)]);
    city_at(&mut w, (20, 10), 2);
    turn(&mut w, &rules);
    assert_eq!((w.units[0].orders, w.units[0].moves_left), (FORTIFYING, 0));
    w.turn += 1;
    w.start_turn(&rules);
    turn(&mut w, &rules);
    assert_eq!(w.units[0].orders, FORTIFIED);
    assert_eq!(w.memory_of(0).flags & FORTIFY, FORTIFY);
    // And stays so.
    w.turn += 1;
    w.start_turn(&rules);
    turn(&mut w, &rules);
    assert_eq!(w.units[0].orders, FORTIFIED);
}

/// Rules under which the rider's advance is past, and its successor.
fn past(w: &mut WorldState, rules: &mut Rules) {
    let end = "T05";
    let rows = &mut rules.sections.get_mut("UNITS").unwrap().rows;
    rows[usize::from(RIDER)][1] = end.into();
    let successor = &mut rows[usize::from(crate::native_ai::tests::VETERAN_RIDER)];
    let prereq = successor.len() - 2;
    successor[prereq] = end.into();
    w.techs[2][0] |= 1 << 5;
    // `turn & slot & 15` is 0 for every slot.
    w.turn = 32;
}

/// Old units are upgraded in a fortress or disbanded, for half their cost in a city, and counted. Nothing
/// takes their place.
#[test]
fn old_units_are_disbanded_or_upgraded_and_counted() {
    let (mut w, mut rules) = stage(&[(RIDER, 2, 20, 10), (GUARD, 2, 20, 10), (RIDER, 2, 10, 20)]);
    city_at(&mut w, (20, 10), 2);
    improve(&mut w, (10, 20), 0x40);
    past(&mut w, &mut rules);
    w.cities[0].shield_box = 3;
    let t = pass(&mut w, &rules);
    assert_eq!((t.disbanded, t.upgraded), (1, 1));
    assert_eq!((w.units[0].id, w.units[1].id), (0, 101));
    assert!(w.cities[0].shield_box > 3);
    assert_eq!(w.units[2].type_id, crate::native_ai::tests::VETERAN_RIDER);

    // With a person who sees the fortress it is disbanded; with one who does not, upgraded.
    for (at, upgraded) in [((12, 20), 0), ((30, 4), 1)] {
        let (mut w, mut rules) = stage(&[(RIDER, 2, 10, 20), (GUARD, 5, at.0, at.1)]);
        improve(&mut w, (10, 20), 0x40);
        // An ally's unit beside it is no enemy.
        (w.diplomacy[2][5], w.diplomacy[5][2]) = (0x2009, 0x2009);
        w.human_mask = 1 << 5;
        past(&mut w, &mut rules);
        all_look(&mut w);
        let t = pass(&mut w, &rules);
        assert_eq!(
            (t.upgraded, t.disbanded),
            (upgraded, 1 - upgraded),
            "{at:?}"
        );
    }
}

/// A disbanded unit's tile is empty for the map too; a stale bit elsewhere stays as it was.
#[test]
fn a_tile_the_pass_empties_stays_empty() {
    let (mut w, mut rules) = stage(&[(RIDER, 2, 20, 10), (RIDER, 2, 4, 4)]);
    improve(&mut w, (20, 10), 1);
    improve(&mut w, (30, 20), 1);
    past(&mut w, &mut rules);
    w.units[1].type_id = GUARD;
    pass(&mut w, &rules);
    let bit = |x, y| w.map.improvements[w.map.stored_index(x, y).unwrap()] & 1;
    assert_eq!(w.units[0].id, 0);
    assert_eq!((bit(20, 10), bit(30, 20), bit(4, 4)), (0, 1, 0));
}

/// The chosen government is taken at once: of equally liked ones the last, and again in eight turns. A
/// production request made before any city has published its totals is counted and leaves the queue alone.
#[test]
fn the_pass_changes_the_government_and_defers_production_without_a_city_cache() {
    let (mut w, rules) = stage(&[(GUARD, 2, 20, 10), (WALL, 3, 34, 20)]);
    city_at(&mut w, (20, 10), 2);
    w.techs[2] = [0xff; 32];
    w.governments[2] = 1;
    let item = w.cities[0].building;
    w.begin_native_units(&rules, 3);
    w.native_ai.as_mut().unwrap().tally = Tally::default();
    let (monarchy, democracy) = (2, 6);
    for (turn, governments, held) in [
        (21, 0, 1),
        (22, 1, democracy),
        (23, 1, democracy),
        (30, 2, monarchy),
    ] {
        if turn == 30 {
            let liked = &mut w.native_ai.as_mut().unwrap().passes[2].liked;
            *liked = [0, 0, 5, 4, 4, -1, -1];
        }
        w.turn = turn;
        w.native_ai
            .iter_mut()
            .for_each(|ai| ai.tribes[2].1 = turn - 1);
        let t = pass(&mut w, &rules);
        assert_eq!((t.governments, t.asks), (governments, 1), "turn {turn}");
        assert_eq!((t.production_without_totals, t.production_choices), (1, 0));
        assert_eq!((w.governments[2], w.cities[0].building), (held, item));
        assert_eq!(t.government_changes, governments, "turn {turn}");
    }
    // A civ whose last settler is disbanded for its age ends; the endings find it.
    let (mut w, mut rules) = stage(&[(SETTLER, 2, 20, 10)]);
    past(&mut w, &mut rules);
    let rows = &mut rules.sections.get_mut("UNITS").unwrap().rows;
    rows[usize::from(SETTLER)][1] = "T05".into();
    let t = pass(&mut w, &rules);
    assert_eq!((t.destroyed, t.disbanded, w.units[0].id), (1, 1, 0));
    assert_eq!(
        w.run_unit_ai(&rules, None, 2),
        crate::player::OrderResult::UnitAiDone
    );
}

/// A damaged foreign unit gives a note only when the civ sees it.
#[test]
fn a_hurt_rival_is_noted_when_it_is_seen() {
    for (at, seen) in [((22, 10), true), ((30, 10), false)] {
        let (mut w, rules) = stage(&[(GUARD, 2, 20, 10), (GUARD, 3, at.0, at.1)]);
        w.units[1].damage = 15;
        all_look(&mut w);
        pass(&mut w, &rules);
        let noted = notes(&w, 2)
            .iter()
            .any(|n| (n.0, n.1, n.2) == (at.0 as i16, 10, 0));
        assert_eq!(noted, seen, "{at:?}");
    }
}

/// What the pass is told of the world: the leader's bent, the lands, the last pass's marks and missions.
#[test]
fn the_pass_is_told_the_truth() {
    let (mut w, _) = stage(&[(GUARD, 2, 20, 10), (GUARD, 3, 22, 10)]);
    let mut rules = stage_rules();
    let rows = &mut rules.sections.get_mut("LEADERS").unwrap().rows;
    (rows[4][7], rows[4][8], rows[4][9]) = ("0".into(), "-1".into(), "1".into());
    let bent = |leader| crate::restart::expansion(&rules, leader);
    assert_eq!((bent(4), bent(5), bent(-1), bent(25)), (-1, 0, 0, 0));

    let n = w.map.terrain.len();
    w.map.landmass_sizes.clear();
    w.map.fertile_land.clear();
    w.map.landmass[..10].fill(2);
    w.map.terrain[..3].copy_from_slice(&[0, 1, 2]);
    w.map.terrain[3..10].fill(3);
    let lands = w.landmass_records();
    assert_eq!((lands.size[2], lands.open[2]), (10, 2));
    assert_eq!(
        (lands.size[1], lands.open[1]),
        ((n - 10) as i16, (n - 10) as i16)
    );

    let mut ai = NativeAi::new(1);
    (ai.memory(0, 100).flags, ai.memory(0, 100).mission) = (0x388, 0x37);
    // Another unit's memory in the slot counts for nothing.
    (ai.memory(1, 999).flags, ai.memory(1, 999).mission) = (0x388, 0x37);
    w.units[1].damage = 1;
    let told = |w: &WorldState, civ, viewer| {
        let (marks, missions) = w.unit_marks(&rules, &ai, civ, viewer);
        let marks: Vec<_> = marks.iter().map(|m| (m.flags, m.seen)).collect();
        (marks, missions)
    };
    assert_eq!(told(&w, 2, 0), (vec![(0x388, 0), (0, 4)], vec![0x37, 0x58]));
    assert_eq!(told(&w, 2, 3), (vec![(0x388, 8), (0, 4)], vec![0x37, 0x58]));
}

/// The round's close counts the others anew and leaves a civ what its own pass counted.
#[test]
fn the_rounds_close_leaves_a_civ_its_own_counts() {
    let (mut w, rules) = stage(&[(GUARD, 2, 20, 10), (WALL, 3, 34, 20)]);
    city_at(&mut w, (20, 10), 2);
    city_at(&mut w, (34, 20), 3);
    let close = |w: &mut WorldState, rules: &Rules| {
        w.finish_round(rules, None, Default::default(), false);
    };
    let counts = |w: &WorldState, c: usize| {
        let s = &w.ai_state;
        (
            w.city_counts[c],
            s.population[c],
            s.city_landmasses[c][1],
            s.landmass_flags[c][1],
        )
    };
    pass(&mut w, &rules);
    let own = counts(&w, 2);
    assert_eq!((own.0, own.1, own.2), (1, 4, 1));
    // The unit AI's mark; a city that grows after the pass.
    w.ai_state.landmass_flags[2][1] |= 0x80;
    (w.cities[0].size, w.cities[1].size) = (6, 6);
    // One taken after it.
    city_at(&mut w, (4, 4), 2);
    let kept = (own.0, own.1, own.2, own.3 | 0x80);
    let mut closed = w.clone();
    close(&mut closed, &rules);
    assert_eq!(counts(&closed, 2), kept);
    assert_eq!(counts(&closed, 3).1, 6);
    // The civ's next pass counts again and drops the mark.
    pass(&mut closed, &rules);
    assert_eq!(counts(&closed, 2), (2, 10, 2, own.3));

    // Without the block, without a pass this turn, or with a new tribe: counted anew.
    let mut without = w.clone();
    without.native_ai = None;
    let mut late = w.clone();
    late.turn += 1;
    let mut heir = w.clone();
    heir.ai_state.leader_ids[2] += 1;
    for mut w in [without, late, heir] {
        close(&mut w, &rules);
        assert_eq!((counts(&w, 2).1, counts(&w, 2).3 & 0x80), (10, 0));
    }
}

/// The new state steers play, so the fingerprint covers it: every civ's tables, and the turn of the others'.
#[test]
fn the_fingerprint_covers_the_tables_of_all() {
    let (mut w, rules) = stage(&[(GUARD, 2, 20, 10), (WALL, 3, 34, 20)]);
    w.human_mask = 1 << 3;
    pass(&mut w, &rules);
    let sum = w.checksum();
    let change = |edit: fn(&mut NativeAi)| {
        let mut other = w.clone();
        edit(other.native_ai.as_mut().unwrap());
        other.checksum()
    };
    assert_ne!(change(|ai| ai.tables[3].military[1] += 1), sum);
    assert_ne!(change(|ai| ai.tables[0].policy[1] ^= 1), sum);
    assert_ne!(change(|ai| ai.watched += 1), sum);
    assert_ne!(change(|ai| ai.units[0].mission ^= 1), sum);
    assert_ne!(
        change(|ai| {
            ai.plans[3].notes[0] = AiSlot {
                x: 1,
                y: 1,
                map: 0,
                kind: 1,
                value: 1,
            }
        }),
        sum
    );
    assert_eq!(
        change(|ai| ai.tally.passes += 1),
        sum,
        "a count is no state"
    );
}

/// In campaigns the pass runs once a turn for each civ, and does all it can do in them.
#[test]
fn the_pass_runs_once_a_civ_and_turn() {
    let mut c = campaign(3, 1);
    let mut before = tally(&c).passes;
    let mut living = c.game.world.living_civs().len() as u64;
    assert_eq!(before, 4);
    for _ in 1..60 {
        c.advance(1).unwrap();
        // One for each civ of the round; one that dies in it may have had its own already.
        let (passes, left) = (tally(&c).passes, c.game.world.living_civs().len() as u64);
        assert!((left.min(living)..=left.max(living)).contains(&(passes - before)));
        (before, living) = (passes, left);
    }
    let t = tally(&c);
    assert!(t.sent > 0 && t.asks > 0 && t.governments > 0, "{t:?}");
    let fortified = c.game.world.units.iter();
    let fortified = fortified.filter(|u| u.id != 0 && u.orders == FORTIFIED);
    assert!(fortified.count() > 3);
}
