use crate::campaign::Campaign;
use crate::native_ai::tests::{campaign, config, rules, tally};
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
