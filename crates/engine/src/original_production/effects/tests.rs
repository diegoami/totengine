use super::*;
use crate::rng::OrigRng;
use std::num::NonZeroU8;

struct Numbers<'a>(std::str::SplitWhitespace<'a>);

impl<'a> Numbers<'a> {
    fn new(line: &'a str) -> Self {
        Self(line.split_whitespace())
    }

    fn take<T: TryFrom<i64>>(&mut self) -> T {
        self.0
            .next()
            .unwrap()
            .parse::<i64>()
            .unwrap()
            .try_into()
            .ok()
            .unwrap()
    }

    fn flag(&mut self) -> bool {
        self.take::<u8>() != 0
    }

    fn done(mut self) {
        assert!(self.0.next().is_none());
    }
}

fn replay_ring(label: &str, groups: &mut std::str::Split<'_, &str>) {
    let mut args = Numbers::new(groups.next().unwrap());
    let mut tiles = Numbers::new(groups.next().unwrap());
    let tiles = {
        let out = std::array::from_fn(|_| {
            let terrain = u8::try_from(tiles.take::<i16>()).ok()?;
            let worked = tiles.flag();
            let advertised_unit_owner = u8::try_from(tiles.take::<i16>()).ok();
            let owner = u8::try_from(tiles.take::<i16>()).ok();
            let units = tiles.take();
            Some(RingTile {
                terrain,
                worked,
                advertised_unit_owner,
                stack: owner.map(|owner| StackHead { owner, units }),
                improvements: tiles.take(),
                irrigation: tiles.take(),
                irrigation_rule: tiles.take(),
                resource: tiles.flag(),
                visible_to: tiles.take(),
                river: tiles.flag(),
            })
        });
        tiles.done();
        out
    };
    let actual = ring(RingInputs {
        scope: Scope::default(),
        owner: args.take(),
        human_mask: args.take(),
        city_flags: args.take(),
        food_surplus: args.take(),
        settlers: args.take(),
        nearest_port_distance: args.take(),
        tiles: &tiles,
    })
    .unwrap();
    args.done();
    let mut result = Numbers::new(groups.next().unwrap());
    let food_surplus = result.take();
    let nearest_port_distance = result.take();
    let weighted_ocean = result.take();
    let foreign_units = result.take();
    let farmland = result.take();
    let slot = usize::try_from(result.take::<i32>()).ok();
    let improvement_bits = result.take();
    let gift = slot.map(|ring_slot| IrrigationGift {
        ring_slot,
        improvement_bits,
    });
    result.done();
    assert_eq!(
        actual,
        RingEffects {
            food_surplus,
            nearest_port_distance,
            weighted_ocean,
            foreign_units,
            farmland,
            gift,
        },
        "{label}"
    );
}

/// With `maps` the worlds have several, and the lines name them and what is fetched.
fn replay_post(label: &str, groups: &mut std::str::Split<'_, &str>, maps: bool) {
    let mut args = Numbers::new(groups.next().unwrap());
    let mut city_data = Numbers::new(groups.next().unwrap());
    let mut units_data = Numbers::new(groups.next().unwrap());
    let ncity = city_data.take::<usize>();
    let mut cities = Vec::with_capacity(ncity);
    let mut stacks = Vec::with_capacity(ncity);
    for _ in 0..ncity {
        cities.push(City {
            live: city_data.flag(),
            owner: city_data.take(),
            buildings: city_data.take(),
            flags: city_data.take(),
            landmass: city_data.take(),
            policy: city_data.take(),
            foreign_neighbour: city_data.flag(),
            elsewhere: maps && city_data.take::<u8>() != 0,
            stack: None,
        });
        let defenders = city_data.take::<i32>();
        let units = city_data.take::<i32>();
        let members = (0..city_data.take::<usize>())
            .map(|_| city_data.take())
            .collect::<Vec<_>>();
        stacks.push((defenders, units, members));
    }
    city_data.done();
    for (city, (defenders, units, members)) in cities.iter_mut().zip(stacks.iter()) {
        city.stack = (*units >= 0).then_some(SourceStack {
            defenders: *defenders,
            units: *units,
            members,
        });
    }
    let nunit = units_data.take::<usize>();
    let mut units = Vec::with_capacity(nunit);
    let mut distance = Vec::with_capacity(nunit);
    for _ in 0..nunit {
        if let Ok(owner) = u8::try_from(units_data.take::<i16>()) {
            units.push(Some(AirUnit {
                owner,
                role: units_data.take(),
                flags: units_data.take(),
                movement: units_data.take(),
                elsewhere: maps && units_data.take::<u8>() != 0,
            }));
            distance.push(
                (0..ncity)
                    .map(|_| units_data.take::<i32>())
                    .collect::<Vec<_>>(),
            );
        } else {
            units.push(None);
            distance.push(Vec::new());
        }
    }
    units_data.done();
    let human_mask = args.take();
    let current_civ = args.take();
    let war_on_owner = args.take();
    let active_wonders = args.take();
    let shield_row = args.take();
    let treasury = args.take();
    let defender_shortage = args.take();
    let comparison_city_slot = args.take();
    let movement_multiplier = NonZeroU8::new(args.take()).unwrap();
    let mut rng = OrigRng::new(args.take());
    let sale_costs = std::array::from_fn(|_| args.take());
    args.done();
    let actual = after_defence(
        PostDefenceInputs {
            scope: Scope::default(),
            human_mask,
            current_civ,
            destination: 0,
            cities: &cities,
            units: &units,
            war_on_owner,
            active_wonders,
            sale_costs,
            shield_row,
            treasury,
            defender_shortage,
            comparison_city_slot,
            movement_multiplier,
        },
        |unit, city| distance[unit][city],
        &mut rng,
    )
    .unwrap();

    let mut expected = Numbers::new(groups.next().unwrap());
    let mut sales = Numbers::new(groups.next().unwrap());
    let mut draws = Numbers::new(groups.next().unwrap());
    let expected_sales: Vec<_> = (0..sales.take::<usize>())
        .map(|_| (sales.take::<u8>(), sales.take::<i32>()))
        .collect();
    let expected_draws: Vec<_> = (0..draws.take::<usize>())
        .map(|_| Interception {
            fighter: draws.take(),
            low: draws.take(),
            high: draws.take(),
            value: draws.take(),
        })
        .collect();
    sales.done();
    draws.done();
    let actual_sales: Vec<_> = actual
        .sales
        .iter()
        .map(|sale| (sale.building as u8, sale.refund))
        .collect();
    assert_eq!(
        actual_sales, expected_sales,
        "{label}: sale order and amounts"
    );
    assert_eq!(actual.treasury, expected.take(), "{label}: treasury");
    assert_eq!(
        actual.destination_buildings,
        expected.take(),
        "{label}: buildings"
    );
    assert_eq!(
        actual.comparison_city_slot,
        expected.take(),
        "{label}: slot carried into scoring"
    );
    assert_eq!(
        actual.transporter_scanned,
        expected.flag(),
        "{label}: transporter scan"
    );
    let expected_source = usize::try_from(expected.take::<i32>()).ok();
    let expected_unit = usize::try_from(expected.take::<i32>()).ok();
    let expected_notice = match expected.take::<u8>() {
        0 => None,
        1 => Some(AirliftNotice::SurvivedAttack),
        2 => Some(AirliftNotice::ShotDown),
        _ => panic!("{label}: unknown notice"),
    };
    assert_eq!(
        actual.airlift.as_ref().map(|a| a.source),
        expected_source,
        "{label}: airlift source"
    );
    assert_eq!(
        actual.airlift.as_ref().map(|a| a.unit),
        expected_unit,
        "{label}: airlift unit"
    );
    assert_eq!(
        actual.airlift.as_ref().and_then(|a| a.notice),
        expected_notice,
        "{label}: notice"
    );
    assert_eq!(
        actual
            .airlift
            .as_ref()
            .map_or_else(Vec::new, |a| a.interceptions.clone()),
        expected_draws,
        "{label}: interceptions"
    );
    if let Some(airlift) = actual.airlift {
        assert_eq!(airlift.destination, 0, "{label}: airlift destination");
    }
    assert_eq!(
        rng.draws(),
        expected_draws.len() as u64,
        "{label}: draw count"
    );
    let mut other = || usize::try_from(expected.take::<i32>()).ok();
    let (source, unit) = if maps {
        (other(), other())
    } else {
        (None, None)
    };
    let fetched = source.zip(unit).map(|(source, unit)| Fetched {
        unit,
        source,
        destination: 0,
    });
    assert_eq!(actual.fetched, fetched, "{label}: from another map");
    assert_eq!(rng.state(), expected.take(), "{label}: final RNG state");
    expected.done();
}

#[test]
fn native_production_effects_replay() {
    const VECTORS: &str =
        include_str!("../../../../../docs/evidence/original-production-effects-vectors.txt");
    let mut count = [0, 0];
    for line in VECTORS.lines().filter(|line| !line.starts_with('#')) {
        let mut groups = line.split(" | ");
        let label = groups.next().unwrap();
        match label.as_bytes()[0] {
            b'R' => {
                replay_ring(label, &mut groups);
                count[0] += 1;
            }
            b'P' => {
                replay_post(label, &mut groups, false);
                count[1] += 1;
            }
            _ => panic!("unknown case {label}"),
        }
        assert!(groups.next().is_none(), "{label}: trailing data");
    }
    assert_eq!(count, [512, 1024]);
}

#[test]
fn native_city_fetch_vectors() {
    let vectors = include_str!("../../../../../docs/evidence/city-fetch-vectors.txt");
    let mut count = 0;
    for line in vectors.lines().filter(|line| !line.starts_with('#')) {
        let mut groups = line.split(" | ");
        let label = groups.next().unwrap();
        replay_post(label, &mut groups, true);
        assert!(groups.next().is_none(), "{label}: trailing data");
        count += 1;
    }
    assert_eq!(count, 1200);
}

#[test]
fn native_production_effects_refuse_unsupported_scope() {
    let mut rng = OrigRng::new(12);
    for (scope, error) in [
        (
            Scope {
                network_game: true,
                ..Scope::default()
            },
            EffectsError::NetworkGame,
        ),
        (
            Scope {
                several_maps: true,
                ..Scope::default()
            },
            EffectsError::MultipleMapsTransporter,
        ),
        (
            Scope {
                space_race: true,
                ..Scope::default()
            },
            EffectsError::SpaceRace,
        ),
    ] {
        assert_eq!(
            ring(RingInputs {
                scope,
                owner: 2,
                human_mask: 2,
                city_flags: 0,
                food_surplus: 0,
                settlers: 0,
                nearest_port_distance: 9999,
                tiles: &[None; RING_TILES],
            }),
            Err(error)
        );
        assert_eq!(
            after_defence(
                PostDefenceInputs {
                    scope,
                    human_mask: 2,
                    current_civ: 2,
                    destination: 0,
                    cities: &[],
                    units: &[],
                    war_on_owner: 0,
                    active_wonders: 0,
                    sale_costs: [0; 4],
                    shield_row: 1,
                    treasury: 0,
                    defender_shortage: 0,
                    comparison_city_slot: 0,
                    movement_multiplier: NonZeroU8::MIN,
                },
                |_, _| unreachable!(),
                &mut rng
            ),
            Err(error)
        );
    }
    assert_eq!(rng.draws(), 0);
}
