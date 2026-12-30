use super::*;
use crate::original_production::situation::native_rows;
use crate::rng::OrigRng;
use std::{fmt::Debug, str::FromStr};

const VECTORS: &str =
    include_str!("../../../../../docs/evidence/original-production-composed-vectors.txt");
const NONE: i32 = i32::MIN;

struct Row<'a>(std::str::SplitWhitespace<'a>);

impl Row<'_> {
    fn number<T: FromStr>(&mut self) -> T
    where
        T::Err: Debug,
    {
        self.0
            .next()
            .expect("missing vector field")
            .parse()
            .expect("invalid vector field")
    }

    fn bit(&mut self) -> bool {
        self.number::<u8>() != 0
    }

    fn vec<T: FromStr>(&mut self) -> Vec<T>
    where
        T::Err: Debug,
    {
        self.0
            .by_ref()
            .map(|token| token.parse().unwrap())
            .collect()
    }

    fn array<T: FromStr, const N: usize>(&mut self) -> [T; N]
    where
        T::Err: Debug,
    {
        std::array::from_fn(|_| self.number())
    }
}

fn rows(line: &str) -> (&str, Vec<Row<'_>>) {
    let mut groups = line.split('|');
    let label = groups.next().unwrap().trim();
    (
        label,
        groups.map(|group| Row(group.split_whitespace())).collect(),
    )
}

struct Source {
    city: effects::City<'static>,
    defenders: i32,
    units: i32,
    members: Vec<usize>,
}

impl Source {
    fn view(&self) -> effects::City<'_> {
        effects::City {
            stack: (self.units >= 0).then_some(effects::SourceStack {
                defenders: self.defenders,
                units: self.units,
                members: &self.members,
            }),
            ..self.city
        }
    }
}

pub(in crate::original_production) struct World<'a> {
    ring: RingQueries,
    defence: situation::DefenceInputs,
    sea: units::Sea,
    sea_one: bool,
    cities: &'a [effects::City<'a>],
    units: &'a [Option<effects::AirUnit>],
    types: &'a [i32],
    distances: &'a [Vec<i32>],
    legacy_map: Option<(&'a [CitySlot], i16, bool)>,
    events: Vec<&'static str>,
    lost: Option<usize>,
    arrived_defender: i32,
    final_count: Option<i32>,
    interception_draws: usize,
    last_army: Option<Army>,
}

impl Queries for World<'_> {
    fn ring(&mut self, _city: usize, _owner: u8) -> RingQueries {
        self.events.push("ring");
        RingQueries {
            tiles: self.ring.tiles,
            nearest_port_distance: self.ring.nearest_port_distance,
        }
    }

    fn stage_irrigation(&mut self, _city: usize, gift: effects::IrrigationGift) {
        self.events.push("irrigation");
        self.ring.tiles[gift.ring_slot]
            .as_mut()
            .unwrap()
            .improvements |= gift.improvement_bits;
    }

    fn defence(&mut self, _city: usize, _owner: u8) -> situation::DefenceInputs {
        self.events.push("defence");
        self.defence
    }

    fn airlift(&self) -> AirliftQueries<'_> {
        AirliftQueries {
            cities: self.cities,
            units: self.units,
        }
    }

    fn fighter_distance(&self, unit: usize, city: usize) -> i32 {
        if let Some((cities, width, flat)) = self.legacy_map {
            let at = cities[city].site;
            let unit = &self.distances[unit];
            let mut dx = (i32::from(at.x) - unit[0]).abs();
            let width = i32::from(width);
            if !flat && dx > width / 2 {
                dx = width - dx;
            }
            return (dx + (i32::from(at.y) - unit[1]).abs()) / 2;
        }
        self.distances[unit][city]
    }

    fn stage_post_defence(&mut self, effects: &effects::PostDefenceEffects) {
        self.events.push("post-defence");
        if let Some(airlift) = &effects.airlift {
            self.interception_draws = airlift.interceptions.len();
            if airlift.notice == Some(effects::AirliftNotice::ShotDown) {
                self.lost = Some(airlift.unit);
            } else if self.units[airlift.unit].unwrap().role == 1 {
                self.arrived_defender = 1;
            }
        }
    }

    fn army_after_effects(&mut self, _owner: u8, mut prior: Army) -> Army {
        self.events.push("army");
        if let Some(lost) = self.lost {
            prior.units -= 1;
            let slot = self.types[lost] as usize;
            prior.by_type[slot] = prior.by_type[slot].saturating_sub(1);
        }
        self.last_army = Some(prior);
        prior
    }

    fn touches_sea_one(&mut self, _city: usize) -> bool {
        self.events.push("coastal");
        self.sea_one
    }

    fn city_sea(&mut self, _city: usize) -> units::Sea {
        self.events.push("sea");
        self.sea
    }

    fn final_defenders(&mut self, _city: usize) -> i32 {
        self.events.push("final-defence");
        let defenders = self.defence.defenders + self.arrived_defender;
        self.final_count = Some(defenders);
        defenders
    }
}

fn option_slot(value: i32) -> Option<usize> {
    usize::try_from(value).ok()
}

fn native_row(line: &str, fail_after_airlift: bool) -> (End, u64) {
    native_row_with(line, fail_after_airlift, |input, queued, world, rng| {
        choose(input, queued, world, rng)
    })
}

pub(in crate::original_production) fn native_row_with(
    line: &str,
    fail_after_airlift: bool,
    drive: impl FnOnce(
        Inputs<'_>,
        &[u8; UNIT_TYPES],
        &mut World<'_>,
        &mut OrigRng,
    ) -> Result<Outcome, Error>,
) -> (End, u64) {
    let (label, groups) = rows(line);
    let legacy = label.starts_with("saved-") || label.starts_with("track-p-");
    let mut rows = groups.into_iter();
    let mut header = rows.next().unwrap();
    let city_index = header.number();
    let map_width = header.number();
    let flat_map = header.bit();
    let human_mask = header.number();
    let game_flags = header.number();
    let food_per_citizen = header.number();
    let difficulty = header.number();
    let policy = header.number();
    let landmass_marked = header.bit();
    let aggression = header.number();
    let government = header.number();
    let owner_city_count = header.number();
    let advice = situation::Recommendations {
        unit: header.bit(),
        improvement: header.bit(),
    };
    let totals = situation::CityTotals {
        food: header.number(),
        settler_food: header.number(),
        settlers: header.number(),
        shields: header.number(),
        support: header.number(),
        trade: header.number(),
        trade_lost: header.number(),
        happy: header.number(),
        unhappy: header.number(),
        shield_row: header.number(),
    };
    let mut treaties = rows.next().unwrap();
    let owner_treaties = treaties.array();
    let cities_on_landmass = treaties.array();
    let mut cities = rows.next().unwrap();
    let city_rows: Vec<_> = (0..cities.number::<usize>())
        .map(|_| CitySlot {
            live: cities.bit(),
            site: situation::Site {
                x: cities.number(),
                y: cities.number(),
                landmass: cities.number(),
            },
            owner: cities.number(),
            founder: cities.number(),
            size: cities.number(),
            flags: cities.number(),
            production: cities.number(),
            shield_box: cities.number(),
            shield_output: cities.number(),
            buildings: cities.number(),
        })
        .collect();
    let mut units = rows.next().unwrap();
    let unit_rows: Vec<_> = (0..units.number::<usize>())
        .map(|_| situation::UnitSlot {
            live: units.bit(),
            owner: units.number(),
            kind: units.number(),
            landmass: units.number(),
            flags: units.number(),
            home: crate::home_of_byte(units.number()),
        })
        .collect();
    let mut types = rows.next().unwrap();
    let unit_init = native_rows(situation::UnitType::default(), |_| situation::UnitType {
        role: types.number(),
        flags: types.number(),
        prerequisite: types.number(),
        obsolete: types.number(),
        civ_mask: types.number(),
    });
    let mut wonders = rows.next().unwrap();
    let wonder_rows = std::array::from_fn(|_| situation::Wonder {
        active_city: option_slot(wonders.number()),
        works_for_owner: wonders.bit(),
        cost: wonders.number(),
    });
    let mut notes = rows.next().unwrap();
    let plan_notes = std::array::from_fn(|_| situation::PlanNote {
        kind: notes.number(),
        landmass: notes.number(),
    });
    let original: [u8; 100] = rows.next().unwrap().array();
    let advance_knowers = std::array::from_fn(|i| original.get(i).copied().unwrap_or(0));
    let baseline = situation::Inputs {
        scope: Scope::default(),
        cities: &city_rows,
        units: &unit_rows,
        unit_types: &unit_init,
        more_types: &[],
        wonders: &wonder_rows,
        advance_knowers: &advance_knowers,
        plan_notes: &plan_notes,
        totals,
        map_width,
        flat_map,
        human_mask,
        game_flags,
        food_per_citizen,
        difficulty,
        city_index,
        policy,
        landmass_marked,
        aggression,
        government,
        owner_city_count,
        treaties: owner_treaties,
        cities_on_landmass,
        recommendations: advice,
    };
    let mut game = rows.next().unwrap();
    let settings = Game {
        turn: game.number(),
        current_civ: game.number(),
        leading_human: game.number(),
        first_human: game.number(),
        strongest_civ: game.number(),
        player_civ: game.number(),
        family: game.number(),
        scenario: game.bit(),
        scenario_flags: game.number(),
        combat_option: game.bit(),
        naval_game_flag: game.bit(),
        human_defence_preference: game.bit(),
        player_preferences_present: game.bit(),
        race: match label.as_bytes() {
            [b'r', b'a', b'c', b'e', race, b'-', ..] => race - b'0',
            _ => 0,
        },
    };
    let move_mult = NonZeroU8::new(game.number()).unwrap();
    let aqueduct_limit = game.number();
    let sewer_limit = game.number();
    let sale_costs = game.array();
    let mut leader = wonders::Leader {
        aggression: game.number(),
        expansion: game.number(),
        civilization: game.number(),
    };
    let cached = CachedExtras {
        shield_waste: game.number(),
        aggressive_units: game.number(),
        supported_units: game.number(),
    };
    let mut landmass = Landmass {
        marks: game.number(),
        city_size_sum: game.number(),
        terrain_tiles: game.number(),
        trade_units: game.number(),
        ..Landmass::default()
    };
    let owner_treaty_tail_attitude = game.number();
    let size_past_last_city = game.number();
    let trade_routes = game.number();
    let best_production_strength = game.number();
    let human_wonder_group_minimum = game.array();
    let seed = game.number();
    let mut raw_civs = rows.next().unwrap();
    let mut active_unit_counts = [[0; UNIT_TYPES]; 8];
    let mut treaties_towards_owner = [0; 8];
    let civs = std::array::from_fn(|i| {
        let civ = Civ {
            scoring: wonders::Civilization {
                cities: raw_civs.number(),
                known_advance_count: raw_civs.number(),
                government: raw_civs.number(),
                gold: raw_civs.number(),
                wonder_groups: raw_civs.array(),
                government_score: raw_civs.number(),
                reputation: raw_civs.number(),
                military_strength: raw_civs.number(),
                knows_advance_73: raw_civs.bit(),
                rank: raw_civs.number(),
                owner_treaty: owner_treaties[i],
            },
            unit_count: raw_civs.number(),
            flags: raw_civs.number(),
            science_rate: raw_civs.number(),
            temple_adjustment: raw_civs.number(),
            sdi_flag: raw_civs.number(),
        };
        treaties_towards_owner[i] = raw_civs.number();
        landmass.military[i] = raw_civs.number();
        landmass.attack[i] = raw_civs.number();
        active_unit_counts[i] = native_rows(0, |_| raw_civs.number());
        civ
    });
    let mut rules = rows.next().unwrap();
    let item_advances = rules.array();
    let wonder_places = rules.array();
    let wonder_obsolete = std::array::from_fn(|_| rules.bit());
    let mut raw_unit_rules = rows.next().unwrap();
    let mut eligibility_units = [eligibility::UnitRule::default(); UNIT_TYPES];
    let unit_rules = native_rows(units::UnitRule::default(), |i| {
        let rules = units::UnitRule {
            role: unit_init[i].role,
            domain: raw_unit_rules.number(),
            attack: raw_unit_rules.number(),
            defence: raw_unit_rules.number(),
            moves: raw_unit_rules.number(),
            cost: raw_unit_rules.number(),
            hits: raw_unit_rules.number(),
            firepower: raw_unit_rules.number(),
            flags: unit_init[i].flags,
        };
        eligibility_units[i] = eligibility::UnitRule {
            role: rules.role,
            domain: rules.domain,
            moves: rules.moves,
            attack: rules.attack,
            defence: rules.defence,
            prerequisite: unit_init[i].prerequisite,
            obsolete: unit_init[i].obsolete,
            civ_mask: unit_init[i].civ_mask,
            forbidden_maps: raw_unit_rules.number(),
        };
        rules
    });
    let mut queues = rows.next().unwrap();
    let owner_advances = crate::tests_support::known(&queues.array::<u8, 13>());
    let queued = native_rows(0, |_| queues.number());
    let mut ring = rows.next().unwrap();
    let nearest_port_distance = ring.number();
    let tiles = std::array::from_fn(|_| {
        let terrain = u8::try_from(ring.number::<i16>()).ok()?;
        let worked = ring.bit();
        let advertised_unit_owner = u8::try_from(ring.number::<i16>()).ok();
        let head = u8::try_from(ring.number::<i16>()).ok();
        let units = ring.number();
        Some(effects::RingTile {
            terrain,
            worked,
            advertised_unit_owner,
            stack: head.map(|owner| effects::StackHead { owner, units }),
            improvements: ring.number(),
            irrigation: ring.number(),
            irrigation_rule: ring.number(),
            resource: ring.bit(),
            visible_to: ring.number(),
            river: ring.bit(),
        })
    });
    let mut queried = rows.next().unwrap();
    let defence = situation::DefenceInputs {
        defenders: queried.number(),
        naval_attackers: queried.number(),
        transports: queried.number(),
        foreign_neighbour: queried.bit(),
    };
    let sea_one = queried.bit();
    let sea = units::Sea {
        id: queried.number(),
        touches_landmasses: queried.number(),
        tiles: queried.number(),
    };
    let mut source = rows.next().unwrap();
    let sources: Vec<_> = (0..city_rows.len())
        .map(|_| {
            let city = effects::City {
                live: source.bit(),
                owner: source.number(),
                buildings: source.number(),
                flags: source.number(),
                landmass: source.number(),
                policy: source.number(),
                foreign_neighbour: source.bit(),
                elsewhere: false,
                stack: None,
            };
            let defenders = source.number();
            let units = source.number();
            let members = (0..source.number::<usize>())
                .map(|_| source.number())
                .collect();
            Source {
                city,
                defenders,
                units,
                members,
            }
        })
        .collect();
    let source_views: Vec<_> = sources.iter().map(Source::view).collect();
    let mut fighters = rows.next().unwrap();
    let mut distances = Vec::new();
    let air_units: Vec<_> = (0..unit_rows.len())
        .map(|_| {
            let owner = u8::try_from(fighters.number::<i16>()).ok();
            if let Some(owner) = owner {
                let unit = effects::AirUnit {
                    owner,
                    role: fighters.number(),
                    flags: fighters.number(),
                    movement: fighters.number(),
                    elsewhere: false,
                };
                let fields = if legacy { 2 } else { city_rows.len() };
                distances.push((0..fields).map(|_| fighters.number()).collect());
                Some(unit)
            } else {
                distances.push(Vec::new());
                None
            }
        })
        .collect();
    let kinds = rows.next().unwrap().vec();
    let mut stray = rows.next().unwrap();
    let stray_rivalry = std::array::from_fn(|_| match u8::try_from(stray.number::<i16>()) {
        Ok(byte) => wonders::StrayRivalry::Defined(byte),
        Err(_) => wonders::StrayRivalry::Undefined,
    });
    let mut world = World {
        ring: RingQueries {
            nearest_port_distance,
            tiles,
        },
        defence,
        sea,
        sea_one,
        cities: &source_views,
        units: &air_units,
        types: &kinds,
        distances: &distances,
        legacy_map: legacy.then_some((&city_rows, map_width, flat_map)),
        events: Vec::new(),
        lost: None,
        arrived_defender: 0,
        final_count: None,
        interception_draws: 0,
        last_army: None,
    };
    let ships = label.contains("-ships-").then(|| {
        let mut row = rows.next_back().unwrap();
        let owner = city_rows[city_index].owner;
        let knows =
            [36, 37, 38].map(|item| advance_known(owner, &owner_advances, item_advances[item]));
        native_ships(
            &mut row,
            owner,
            &baseline,
            &settings,
            wonder_places[25],
            knows,
        )
    });
    let mut rng = OrigRng::new(seed);
    if fail_after_airlift {
        leader.civilization = -3;
    }
    let result = drive(
        Inputs {
            situation: baseline,
            cached,
            rules: Rules {
                eligibility: eligibility::Rules {
                    units: &eligibility_units,
                    item_advances: &item_advances,
                    wonder_places: &wonder_places,
                },
                units: &unit_rules,
                movement_multiplier: move_mult,
                unit_limit: 512,
                aqueduct_limit,
                sewer_limit,
                sale_costs,
            },
            game: settings,
            leader,
            landmass,
            civs: &civs,
            owner_advances,
            active_unit_counts: &active_unit_counts,
            owner_treaty_tail_attitude,
            treaties_towards_owner,
            size_past_last_city,
            trade_routes,
            best_production_strength,
            human_wonder_group_minimum,
            wonder_obsolete: &wonder_obsolete,
            stray_rivalry: &stray_rivalry,
            ships,
        },
        &queued,
        &mut world,
        &mut rng,
    );
    if fail_after_airlift {
        assert!(matches!(result, Err(Error::InvalidFacts)), "{label}");
        assert_eq!(rng, OrigRng::new(seed), "{label}: RNG rolled back");
        assert!(
            world.events.contains(&"post-defence") && world.interception_draws > 0,
            "{label}: failed after staging and a draw"
        );
        return (End::EarlyUnit, 0);
    }
    let outcome = result.unwrap_or_else(|error| panic!("{label}: {error:?}"));
    check_native(label, &outcome, &world, &rng, &mut rows);
    (outcome.end, rng.draws())
}

fn check_native<'a>(
    label: &str,
    outcome: &Outcome,
    world: &World<'_>,
    rng: &OrigRng,
    rows: &mut impl Iterator<Item = Row<'a>>,
) {
    let mut final_row = rows.next().unwrap();
    assert_eq!(outcome.choice, final_row.number(), "{label}: final choice");
    let as_option = |v| (v != NONE).then_some(v);
    assert_eq!(
        outcome.unit_recommendation,
        as_option(final_row.number()),
        "{label}: unit advice"
    );
    assert_eq!(
        outcome.improvement_recommendation,
        as_option(final_row.number()),
        "{label}: improvement advice"
    );
    let end = match final_row.number::<u8>() {
        0 => End::EarlyUnit,
        1 => End::UnitCeiling,
        2 => End::Scored,
        _ => panic!("bad native end"),
    };
    assert_eq!(outcome.end, end, "{label}: native exit");
    assert_eq!(rng.state(), final_row.number(), "{label}: RNG state");
    if let Some(scores) = outcome.scores {
        for slot in [scores.overall, scores.improvement, scores.unit] {
            assert_eq!(
                (slot.choice, slot.score),
                (final_row.number(), final_row.number()),
                "{label}: best slots"
            );
        }
    }
    assert!(final_row.0.next().is_none(), "{label}: extra best slots");
    let mut ring = rows.next().unwrap();
    let actual_ring = &outcome.trace.ring;
    assert_eq!(
        [
            actual_ring.food_surplus,
            actual_ring.nearest_port_distance,
            actual_ring.weighted_ocean,
            actual_ring.foreign_units,
            actual_ring.farmland
        ],
        ring.array(),
        "{label}: ring"
    );
    let gift = actual_ring.gift.map_or((-1, 0), |gift| {
        (gift.ring_slot as i32, gift.improvement_bits)
    });
    assert_eq!(gift, (ring.number(), ring.number()), "{label}: gift");
    if gift.0 >= 0 {
        assert_eq!(
            world.events[0..2],
            ["ring", "irrigation"],
            "{label}: irrigation order"
        );
    }
    let mut defence = rows.next().unwrap();
    let mut effects = rows.next().unwrap();
    let mut sales = rows.next().unwrap();
    let mut draws = rows.next().unwrap();
    if let Some(actual) = outcome.trace.defence {
        assert_eq!(
            [
                i32::from(actual.enemy_without_local_city),
                actual.ships,
                actual.shortage,
                actual.serious_shortage
            ],
            defence.array(),
            "{label}: defence"
        );
        assert!(
            world.events.iter().position(|&s| s == "post-defence")
                < world.events.iter().position(|&s| s == "army")
        );
    } else {
        assert!(!world.events.contains(&"defence"));
    }
    if let Some(actual) = &outcome.trace.effects {
        assert_eq!(actual.treasury, effects.number(), "{label}: treasury");
        assert_eq!(
            actual.destination_buildings,
            effects.number(),
            "{label}: buildings"
        );
        assert_eq!(
            actual.comparison_city_slot,
            effects.number(),
            "{label}: carried city slot"
        );
        assert_eq!(
            actual.transporter_scanned,
            effects.bit(),
            "{label}: transporter scan"
        );
        let flight = actual.airlift.as_ref().map_or((-1, -1, 0), |flight| {
            (
                flight.source as i32,
                flight.unit as i32,
                match flight.notice {
                    None => 0,
                    Some(effects::AirliftNotice::SurvivedAttack) => 1,
                    Some(effects::AirliftNotice::ShotDown) => 2,
                },
            )
        });
        assert_eq!(
            flight,
            (effects.number(), effects.number(), effects.number()),
            "{label}: airlift"
        );
        assert_eq!(
            world.final_count.unwrap_or(-1),
            effects.number(),
            "{label}: final stack query"
        );
        let army = world.last_army.unwrap();
        assert_eq!(
            army.units,
            effects.number(),
            "{label}: unit count after effects"
        );
        assert_eq!(
            army.by_type,
            native_rows(0, |_| effects.number()),
            "{label}: type counts after effects"
        );
        for sale in &actual.sales {
            assert_eq!(
                (sale.building as u8, sale.refund),
                (sales.number(), sales.number()),
                "{label}: sale"
            );
        }
        if let Some(flight) = &actual.airlift {
            for draw in &flight.interceptions {
                assert_eq!(
                    (draw.fighter, draw.low, draw.high, draw.value),
                    (
                        draws.number(),
                        draws.number(),
                        draws.number(),
                        draws.number()
                    ),
                    "{label}: RNG schedule"
                );
            }
            assert_eq!(
                flight.interceptions.len() as u64,
                rng.draws(),
                "{label}: draw count"
            );
        }
        assert!(
            effects.0.next().is_none() && sales.0.next().is_none() && draws.0.next().is_none(),
            "{label}: extra effects"
        );
    }
    let scored = |mut row: Row<'_>| -> Vec<[i32; 3]> {
        let fields = row.vec::<i32>();
        let (scores, tail) = fields.as_chunks::<3>();
        assert!(tail.is_empty(), "{label}: incomplete score");
        scores.to_vec()
    };
    let actual_improvements: Vec<_> = outcome
        .trace
        .improvements
        .iter()
        .map(|s| [i32::from(s.item), s.raw.points, s.weighted])
        .collect();
    assert_eq!(
        actual_improvements,
        scored(rows.next().unwrap()),
        "{label}: improvements"
    );
    let actual_wonders: Vec<_> = outcome
        .trace
        .wonders
        .iter()
        .enumerate()
        .filter_map(|(id, s)| s.map(|s| [40 + id as i32, s.raw_points, s.weighted_score]))
        .collect();
    assert_eq!(
        actual_wonders,
        scored(rows.next().unwrap())
            .into_iter()
            .filter(|s| s[2] != NONE)
            .collect::<Vec<_>>(),
        "{label}: wonders"
    );
    let actual_envoys: Vec<_> = outcome
        .trace
        .envoys
        .iter()
        .map(|(id, s)| [i32::from(*id), s.points, s.score])
        .collect();
    assert_eq!(
        actual_envoys,
        scored(rows.next().unwrap())
            .into_iter()
            .filter(|s| s[2] != NONE)
            .collect::<Vec<_>>(),
        "{label}: envoys"
    );
    let actual_units: Vec<_> = outcome
        .trace
        .units
        .iter()
        .map(|(id, s)| {
            [
                i32::from(*id),
                s.counted.unwrap_or(NONE),
                s.score.unwrap_or(NONE),
            ]
        })
        .collect();
    assert_eq!(
        actual_units,
        scored(rows.next().unwrap()),
        "{label}: unit scores"
    );
    assert!(rows.next().is_none(), "{label}: unread vector groups");
}

#[test]
fn native_composed_chooser() {
    let mut stats = [0; 3];
    let mut draws = 0;
    for line in VECTORS.lines().filter(|line| !line.starts_with('#')) {
        let (end, rolls) = native_row(line, false);
        stats[end as usize] += 1;
        draws += rolls;
    }
    assert!(
        stats.iter().all(|count| *count > 0) && draws > 0,
        "{stats:?}, {draws}"
    );
}

/// The whole chooser with a space race on and no part of a ship to be built.
#[test]
fn native_composed_chooser_in_a_space_race() {
    let vectors =
        include_str!("../../../../../docs/evidence/original-production-race-composed-vectors.txt");
    let mut races = [0; 3];
    for line in vectors.lines().filter(|line| !line.starts_with('#')) {
        native_row(line, false);
        races[usize::from(line.as_bytes()[4] - b'0')] += 1;
    }
    assert!(races[0] == 0 && races[1] > 50 && races[2] > 50, "{races:?}");
}

/// The last group of a row with ships.
fn native_ships(
    row: &mut Row<'_>,
    owner: u8,
    baseline: &situation::Inputs<'_>,
    game: &Game,
    apollo: i16,
    knows: [bool; 3],
) -> space::Ships {
    let (year, arrival): (i32, i32) = (row.number(), row.number());
    let carried = row.array();
    let costs: [i32; 3] = row.array();
    let civs: [(u8, i32, [i32; 6]); 8] =
        std::array::from_fn(|_| (row.number(), row.number(), row.array()));
    let rival = |(flags, arrives, _): (u8, i32, [i32; 6])| space::Rival {
        launched: flags & 2 != 0,
        arrives,
    };
    let people: Vec<_> = (1..8)
        .filter(|c| baseline.human_mask >> c & 1 != 0)
        .map(|c| civs[c])
        .collect();
    let own = civs[usize::from(owner)];
    let plan = space::Plan {
        ship: rival(own),
        parts: own.2,
        carried,
        knows,
        year,
        arrival,
    };
    let rivals: Vec<_> = people.iter().copied().map(rival).collect();
    let worth = |parts: [i32; 6]| {
        let parts = parts.iter().enumerate();
        parts
            .map(|(k, n)| n * costs[k.div_ceil(2).min(2)])
            .sum::<i32>()
    };
    let over = baseline.game_flags & 2 != 0;
    space::Ships {
        open: apollo != -1 && (year > 0 || game.scenario) && own.0 & 2 == 0,
        useful: !over && matches!(plan.next(0, &rivals), space::NextPart::Group(_)),
        person_has_the_frame: baseline.human_mask >> owner & 1 != 0 && own.2[0] >= 38,
        begun: people.iter().any(|p| p.0 & 1 != 0),
        launched: !over && people.iter().any(|p| p.0 & 2 != 0),
        worth: worth(own.2),
        leading_worth: worth(civs[usize::from(game.leading_human)].2),
    }
}

/// The whole chooser with ships: the race is on, and their parts may be built.
#[test]
fn native_ai_space_chooser() {
    let vectors =
        include_str!("../../../../../docs/evidence/original-production-ships-composed-vectors.txt");
    let mut chosen = std::collections::BTreeMap::new();
    for line in vectors.lines().filter(|line| !line.starts_with('#')) {
        let forgot = line.trim_end().ends_with(" 1");
        native_row_with(line, false, |input, queued, world, rng| {
            let outcome = choose(input, queued, world, rng)?;
            assert_eq!(outcome.trace.forgot, forgot, "{line:.40}");
            *chosen.entry(outcome.choice.clamp(-39, -35)).or_insert(0) += 1;
            Ok(outcome)
        });
    }
    assert_eq!(
        chosen.into_iter().collect::<Vec<_>>(),
        [(-39, 2), (-36, 14), (-35, 330)]
    );
}

#[test]
fn native_composed_chooser_stages_effects_and_rng() {
    let line = VECTORS
        .lines()
        .filter(|line| line.starts_with("effects-"))
        .find(|line| {
            line.split('|')
                .nth_back(4)
                .is_some_and(|draws| !draws.trim().is_empty())
        })
        .expect("recorded airlift with a draw");
    native_row(line, true);
}

#[test]
fn native_composed_final_rules_boundaries() {
    let advances = [-1; 68];
    let unit_rules = [eligibility::UnitRule::default(); UNIT_TYPES];
    let places = [-1; WONDERS];
    let rules = eligibility::Rules {
        units: &unit_rules,
        item_advances: &advances,
        wonder_places: &places,
    };
    let obsolete = [false; WONDERS];
    let mut census = situation::Census {
        queued: [0; UNIT_TYPES],
        present: [0; UNIT_TYPES],
        wonder_rivals: [0; WONDERS],
        barracks: 0,
        airports: 0,
        transporters: 0,
        ports: 0,
        palaces: 0,
        largest_palace_city: 0,
        own_ship_parts: 0,
        foreign_human_ship_parts: 0,
        own_same_production: 0,
        own_same_with_more_output: 0,
        foreign_same_production: 0,
        other_local_wonders: 0,
        own_units: 0,
        flagged_settlers: 0,
        homeless_settlers: 0,
        city_slots_scanned: 1,
    };
    let mut stage = Stage {
        city: CitySlot {
            live: true,
            production: -42,
            flags: 0x10,
            shield_box: 39,
            ..CitySlot::default()
        },
        inherited_city_size: 0,
        active_wonders: 0,
        defence: situation::Defence {
            enemy_without_local_city: false,
            ships: 0,
            wanted: None,
            shortage: 1,
            serious_shortage: 0,
        },
        treasury: 0,
        army: Army {
            units: 0,
            by_type: [0; UNIT_TYPES],
        },
    };
    let mut best = envoys::EnvoyBest {
        overall: envoys::EnvoySlot {
            choice: 4,
            score: 500,
        },
        building: envoys::EnvoySlot {
            choice: -4,
            score: 499,
        },
        unit: envoys::EnvoySlot {
            choice: 7,
            score: 501,
        },
    };
    let no_stack_query = || panic!("unexpected final defender query");
    assert_eq!(
        final_choice(
            stage,
            true,
            best,
            &census,
            &rules,
            &obsolete,
            no_stack_query
        ),
        4
    );
    stage.city.flags |= 0x1000000 | 0x2000000;
    assert_eq!(
        final_choice(
            stage,
            true,
            best,
            &census,
            &rules,
            &obsolete,
            no_stack_query
        ),
        NO_OPINION
    );
    stage.city.flags &= !0x1000000;
    assert_eq!(
        final_choice(
            stage,
            true,
            best,
            &census,
            &rules,
            &obsolete,
            no_stack_query
        ),
        -4
    );
    best.building.choice = NO_OPINION;
    assert_eq!(
        final_choice(
            stage,
            true,
            best,
            &census,
            &rules,
            &obsolete,
            no_stack_query
        ),
        NO_OPINION
    );

    stage.city.flags = 0;
    assert_eq!(
        final_choice(stage, false, best, &census, &rules, &obsolete, || 2),
        -42
    );
    assert_eq!(
        final_choice(stage, false, best, &census, &rules, &obsolete, || 1),
        4
    );
    census.own_same_production = 1;
    assert_eq!(
        final_choice(
            stage,
            false,
            best,
            &census,
            &rules,
            &obsolete,
            no_stack_query
        ),
        4
    );
    best.overall.choice = -43;
    assert_eq!(
        final_choice(
            stage,
            false,
            best,
            &census,
            &rules,
            &obsolete,
            no_stack_query
        ),
        -4
    );
    stage.city.buildings = 1 << 4;
    assert_eq!(
        final_choice(
            stage,
            false,
            best,
            &census,
            &rules,
            &obsolete,
            no_stack_query
        ),
        -43
    );
    stage.city.production = -1;
    assert_eq!(
        final_choice(
            stage,
            false,
            best,
            &census,
            &rules,
            &obsolete,
            no_stack_query
        ),
        -1
    );
}

#[test]
fn legacy_native_composed() {
    // The install-backed inputs are regenerated locally and stay out of Git.
    let Some(directory) = std::env::var_os("TOTENGINE_COMPOSED_LEGACY") else {
        return;
    };
    let mut paths: Vec<_> = std::fs::read_dir(directory)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "txt"))
        .collect();
    paths.sort_unstable();
    assert!(!paths.is_empty(), "missing legacy vectors");
    let mut checked = 0;
    for path in paths {
        let vectors = std::fs::read_to_string(path).unwrap();
        for line in vectors.lines().filter(|line| !line.starts_with('#')) {
            native_row(line, false);
            checked += 1;
        }
    }
    assert!(checked > 0, "missing legacy cases");
    eprintln!("checked {checked} install-backed chooser cases");
}
