use super::envoys::{Envoys, Mission};
use super::odds::Odds;
use super::purse::Purse;
use super::strike::Strike;
use super::*;
use crate::city_production::{HurryQuote, SaleQuote};
use crate::finance::CityFinance;
use crate::player::{CityEconomyView, CityView, Closer, OrderResult, TileView, UnitView};
use tot_kit::Rules;

fn city(index: usize, owner: u8, x: u16, y: u16) -> CityView {
    CityView {
        index,
        name: String::new(),
        owner,
        x,
        y,
        size: 4,
        building: None,
        shield_box: None,
        output: None,
    }
}

/// Open land of 20 by 16, all of it known, with nobody on it.
fn field() -> Observation {
    // The Diplomat is one type too many for a generated game, and the view knows nothing of types.
    let plain = crate::native_ai::tests::rules();
    let world = crate::newgame::generate(Default::default(), &plain).unwrap();
    let mut obs = world.observe(&plain, 1, None);
    (obs.w2, obs.h, obs.wraps) = (40, 16, false);
    let land = TileView {
        terrain: 1,
        river: false,
        special: false,
        road: false,
        rail: false,
    };
    obs.seen = vec![Some(land); 20 * 16];
    obs.improvements = vec![0; 20 * 16];
    obs.treasury = 5000;
    obs.units.clear();
    obs.unit_orders.clear();
    obs.cities.clear();
    obs.city_economy.clear();
    obs.closer = Some(Closer {
        dies_alone: false,
        vital: Vec::new(),
        damage: Vec::new(),
        walled: Vec::new(),
        objectives: Vec::new(),
        hurry: Vec::new(),
        sales: Vec::new(),
        asks: Vec::new(),
        friends: Vec::new(),
    });
    obs
}

fn closer(obs: &mut Observation) -> &mut Closer {
    obs.closer.as_mut().unwrap()
}

mod keep;
mod landing;

// The purse.

fn economy(index: usize, kinds: &[u8]) -> CityEconomyView {
    let mut buildings = [0; 5];
    for k in kinds {
        buildings[usize::from(k / 8)] |= 1 << (k % 8);
    }
    CityEconomyView {
        index,
        food_surplus: 0,
        net_shields: 0,
        finance: CityFinance {
            luxuries: 0,
            science: 0,
            taxes: 0,
        },
        happy: 4,
        unhappy: 0,
        upkeep: 0,
        buildings,
        growth_block: None,
        available_improvements: Vec::new(),
        scripted_units: None,
    }
}

/// One city with these buildings, each for sale at ten times its number.
fn town(kinds: &[u8]) -> Observation {
    let mut obs = field();
    obs.cities = vec![city(3, 1, 10, 8)];
    obs.improvement_upkeep = [1; 36];
    stock(&mut obs, kinds);
    obs
}

fn stock(obs: &mut Observation, kinds: &[u8]) {
    obs.city_economy = vec![economy(3, kinds)];
    let quote = |&improvement: &u8| SaleQuote {
        city_id: 1,
        improvement,
        income: 10 * i32::from(improvement),
        treasury: 0,
    };
    closer(obs).sales = vec![(3, kinds.iter().map(quote).collect())];
}

fn sold(order: Option<Order>) -> Option<u8> {
    order.map(|o| match o {
        Order::SellImprovement { city: 3, quote } => quote.improvement,
        other => panic!("{other}"),
    })
}

#[test]
fn the_dearest_building_goes_and_one_a_turn() {
    let mut obs = town(&[6, 12, 15]);
    obs.improvement_upkeep[6] = 3;
    let mut purse = Purse::new(1 << 6 | 1 << 15);
    assert_eq!(sold(purse.order(&obs)), Some(6), "what costs most to keep");
    assert_eq!(sold(purse.order(&obs)), None, "one a city and turn");
    obs.turn += 1;
    stock(&mut obs, &[12, 15]);
    assert_eq!(sold(purse.order(&obs)), Some(15));
    obs.turn += 1;
    stock(&mut obs, &[12]);
    assert_eq!(sold(purse.order(&obs)), None, "it is not on the list");
}

/// The original's AI builds for less than a sale brings, so what it builds is not sold.
#[test]
fn what_was_built_since_is_not_sold() {
    let mut obs = town(&[6]);
    let mut purse = Purse::new(1 << 6 | 1 << 15);
    assert_eq!(sold(purse.order(&obs)), Some(6));
    for kinds in [&[][..], &[6], &[6, 15]] {
        obs.turn += 1;
        stock(&mut obs, kinds);
        assert_eq!(sold(purse.order(&obs)), None, "{kinds:?}");
    }
    // A city that was lost comes back with what it has then.
    obs.turn += 1;
    obs.city_economy.clear();
    assert_eq!(sold(purse.order(&obs)), None);
    obs.turn += 1;
    stock(&mut obs, &[15]);
    assert_eq!(sold(purse.order(&obs)), Some(15));
}

#[test]
fn what_a_city_needs_stays() {
    let goes = |kind: u8, change: fn(&mut Observation)| {
        let mut obs = town(&[kind]);
        change(&mut obs);
        sold(Purse::new(u64::MAX).order(&obs)).is_some()
    };
    for kind in [5, 10, 22] {
        assert!(!goes(kind, |o| o.city_economy[0].finance.taxes = 10));
        assert!(goes(kind, |o| o.city_economy[0].finance.taxes = 9));
    }
    for (kind, calms) in [(4, 2), (11, 3), (14, 3)] {
        assert!(goes(kind, |_| ()), "nobody is unhappy");
        let edge = |n: i32| {
            let mut obs = town(&[kind]);
            obs.city_economy[0].unhappy = n;
            sold(Purse::new(u64::MAX).order(&obs)).is_some()
        };
        assert!(edge(4 - calms) && !edge(5 - calms), "{kind}");
    }
    for (kind, size) in [(9, 7), (23, 15)] {
        let at = |n: u16| {
            let mut obs = town(&[kind]);
            obs.cities[0].size = n;
            sold(Purse::new(u64::MAX).order(&obs)).is_some()
        };
        assert!(at(size - 1) && !at(size), "{kind}");
    }
}

// The envoys.

struct Land {
    rules: Rules,
    envoy: u8,
    obs: Observation,
    /// What the enemy's city asks.
    price: i32,
}

/// The enemy's city 5, a major objective, at (20, 8), and one of ours at (4, 8).
fn land() -> Land {
    let (rules, envoy) = crate::native_ai::tests::with_envoy();
    let mut obs = field();
    obs.cities = vec![city(2, 1, 4, 8), city(5, 2, 20, 8)];
    closer(&mut obs).objectives = vec![(5, 3)];
    Land {
        rules,
        envoy,
        obs,
        price: 500,
    }
}

impl Land {
    fn put(&mut self, index: usize, x: u16, y: u16) {
        let moves_left = 2 * self.obs.movement_parts;
        self.obs.units.push(UnitView {
            index,
            type_id: self.envoy,
            owner: 1,
            x,
            y,
            moves_left,
            veteran: false,
        });
    }

    fn skill(&self, envoys: usize, pays: i32) -> Envoys {
        Envoys::new(&self.rules, 7, 1, Mission { envoys, pays })
    }

    /// Lets the skill order what it wants this turn, its steps carried out; what it ordered.
    fn turn(&mut self, skill: &mut Envoys) -> Vec<Order> {
        let mut given = Vec::new();
        while let Some(order) = skill.order(&self.obs) {
            given.push(order);
            assert!(given.len() < 50, "{given:?}");
            self.obs.last_result = Some(OrderResult::Moved);
            if let Order::SetProduction { city, item } = order {
                let c = self.obs.cities.iter_mut().find(|c| c.index == city);
                c.unwrap().building = Some(item);
            }
            if let Order::Move { unit, to } = order {
                let parts = self.obs.movement_parts;
                let taken = (self.obs.cities.iter()).any(|c| c.owner != 1 && (c.x, c.y) == to);
                assert!(!taken, "nobody walks into a stranger's city");
                let u = self.obs.units.iter_mut().find(|u| u.index == unit).unwrap();
                (u.x, u.y) = to;
                u.moves_left = u.moves_left.saturating_sub(parts);
                let asks = u.moves_left > 0 && self.apart(to, (20, 8)) == 1;
                closer(&mut self.obs).asks = if asks {
                    vec![(unit, 5, self.price)]
                } else {
                    Vec::new()
                };
            }
        }
        given
    }

    fn next_day(&mut self) {
        self.obs.turn += 1;
        for u in self.obs.units.iter_mut().filter(|u| u.owner == 1) {
            u.moves_left = 2 * self.obs.movement_parts;
        }
    }

    fn at(&self, unit: usize) -> (u16, u16) {
        let u = self.obs.units.iter().find(|u| u.index == unit).unwrap();
        (u.x, u.y)
    }

    fn apart(&self, a: (u16, u16), b: (u16, u16)) -> i32 {
        let [ax, ay, bx, by] = [a.0, a.1, b.0, b.1].map(i32::from);
        crate::placement::diamond_distance(40, false, ax, ay, bx, by)
    }
}

/// It goes there in some days, asks beside the city, and buys when twice the price is there.
#[test]
fn an_envoy_walks_to_the_city_asks_and_buys() {
    for (gold, pays, buys) in [(1000, 167, true), (999, 167, false), (1000, 166, false)] {
        let mut l = land();
        l.put(0, 4, 8);
        l.obs.treasury = gold;
        let mut skill = l.skill(1, pays);
        let wanted = Order::InciteRevolt {
            unit: 0,
            city: 5,
            choice: 1,
        };
        let mut bought = false;
        for day in 0..6 {
            let before = l.apart(l.at(0), (20, 8));
            let given = l.turn(&mut skill);
            bought |= given.contains(&wanted);
            assert!(day > 2 || l.apart(l.at(0), (20, 8)) < before, "day {day}");
            l.next_day();
        }
        assert_eq!(bought, buys, "{gold} {pays}");
        if !buys {
            assert!(l.apart(l.at(0), (20, 8)) > 1, "no night at the gate");
        }
    }
}

/// Points times what one may cost; what was ours is worth something without points; no city of a friend.
#[test]
fn only_a_city_worth_its_price_is_gone_for() {
    let goes = |pays: i32, change: &dyn Fn(&mut Land)| {
        let mut l = land();
        l.put(0, 10, 8);
        change(&mut l);
        let mut skill = l.skill(1, pays);
        !l.turn(&mut skill).is_empty()
    };
    // It is guessed at 75 a citizen: 300 for three points.
    assert!(goes(100, &|_| ()) && !goes(99, &|_| ()));
    assert!(!goes(5000, &|l| closer(&mut l.obs).objectives.clear()));
    assert!(!goes(5000, &|l| closer(&mut l.obs).friends = vec![2]));
    // Too far: over the sea there is no way at all.
    assert!(!goes(5000, &|l| {
        for row in l.obs.seen.chunks_mut(20) {
            row[7] = None;
            row[8] = None;
        }
    }));
    // A city that was ours: half the price, and four tenths of a point.
    let mut l = land();
    closer(&mut l.obs).objectives.clear();
    l.put(0, 10, 8);
    l.obs.cities[1].owner = 1;
    let mut skill = l.skill(1, 375);
    assert_eq!(l.turn(&mut skill), []);
    l.next_day();
    l.obs.cities[1].owner = 2;
    assert!(!l.turn(&mut skill).is_empty());
}

/// A scenario may have more kinds of ground than the original's eleven, and close some of them.
#[test]
fn an_envoy_knows_every_ground() {
    let across = |rules: &Rules, terrain: u8| {
        let mut l = land();
        l.rules = rules.clone();
        l.put(0, 10, 8);
        for row in l.obs.seen.chunks_mut(20) {
            for tile in row[7..9].iter_mut().flatten() {
                tile.terrain = terrain;
            }
        }
        let mut skill = l.skill(1, 5000);
        !l.turn(&mut skill).is_empty()
    };
    let open = land().rules;
    assert!(across(&open, 0) && across(&open, 11) && across(&open, 15));
    assert!(!across(&open, 10), "the sea");
    let mut closed = open.clone();
    let rows = &mut closed.sections.get_mut("TERRAIN").unwrap().rows;
    rows.resize(16, vec![String::new(); 16]);
    rows[11].resize(16, String::new());
    rows[11][15] = "yes".into();
    assert!(!across(&closed, 11) && across(&closed, 12));
}

/// The cheapest point first, each city one envoy, the nearest.
#[test]
fn each_city_gets_the_nearest_envoy() {
    let mut l = land();
    l.obs.cities.push(city(6, 2, 20, 2));
    closer(&mut l.obs).objectives.push((6, 1));
    l.put(0, 12, 8);
    l.put(1, 14, 8);
    let mut skill = l.skill(2, 1000);
    l.turn(&mut skill);
    assert!(l.at(1).0 > 14, "to the major one");
    assert_ne!(l.at(0), (12, 8), "to the other");
    assert!(l.apart(l.at(0), (20, 2)) < l.apart((12, 8), (20, 2)));
    // One city, two envoys: the farther one stays.
    let mut l = land();
    l.put(0, 12, 8);
    l.put(1, 14, 8);
    let mut skill = l.skill(2, 1000);
    l.turn(&mut skill);
    assert!(l.at(1) != (14, 8) && l.at(0) == (12, 8));
}

/// A night beside a soldier is worth a detour; a step that is refused is not tried again.
#[test]
fn an_envoy_sleeps_away_from_soldiers_and_minds_refusals() {
    let mut l = land();
    l.put(0, 8, 8);
    let mut foe = l.obs.units[0].clone();
    (foe.index, foe.owner, foe.type_id, foe.x, foe.y) = (9, 2, 1, 14, 8);
    l.obs.units.push(foe);
    let mut skill = l.skill(1, 1000);
    l.turn(&mut skill);
    assert!(l.apart(l.at(0), (14, 8)) > 1, "{:?}", l.at(0));

    let mut l = land();
    l.put(0, 8, 8);
    let mut skill = l.skill(1, 1000);
    let Some(Order::Move { to, .. }) = skill.order(&l.obs) else {
        panic!()
    };
    l.obs.last_result = Some(OrderResult::Rejected("no"));
    let Some(Order::Move { to: other, .. }) = skill.order(&l.obs) else {
        panic!()
    };
    assert_ne!(to, other);
}

/// The nearest town makes one, as many as are wanted, and it is bought when it costs little beside the treasury.
#[test]
fn envoys_are_made_where_they_are_wanted() {
    let mut l = land();
    l.obs.cities.push(city(7, 1, 12, 8));
    let item = l.envoy as i8;
    let mut skill = l.skill(1, 1000);
    assert_eq!(l.turn(&mut skill), [Order::SetProduction { city: 7, item }]);
    l.obs.cities[2].building = Some(item);
    let quote = HurryQuote {
        city_id: 8,
        item,
        stored: 1,
        required: 30,
        price: 100,
        treasury: 0,
    };
    closer(&mut l.obs).hurry = vec![(7, quote)];
    l.obs.treasury = 799;
    assert_eq!(l.turn(&mut skill), []);
    l.obs.treasury = 800;
    assert_eq!(
        l.turn(&mut skill),
        [Order::BuyProduction { city: 7, quote }]
    );
    // With nobody to go to there is nothing to buy or build.
    l.next_day();
    l.obs.cities.remove(1);
    assert_eq!(l.turn(&mut skill), []);
}

/// A computer's city sells as a person's does: one building a turn, for as much, by the quote it was shown.
#[test]
fn a_computers_city_sells_one_building_a_turn() {
    let rules = crate::native_ai::tests::rules();
    let mut w = crate::newgame::generate(Default::default(), &rules).unwrap();
    let civ = w.living_civs()[0];
    let u = w.units.iter().find(|u| u.owner == civ).unwrap();
    let (x, y) = (u.x, u.y);
    let city = w.create_city(&rules, civ, x, y).unwrap();
    w.start_turn(&rules);
    w.cities[city].buildings[0] |= 1 << 3 | 1 << 6;
    let ask = |w: &crate::WorldState, id| w.sale_price(&rules, civ, city, id);
    let shown = [ask(&w, 3).unwrap(), ask(&w, 6).unwrap()];
    w.human_mask = 1 << civ;
    let person = [3, 6].map(|id| w.quote_sale(&rules, civ, city, id).unwrap());
    assert_eq!(shown, person);
    w.human_mask = 0;
    let gold = w.treasury[usize::from(civ)];
    let sell = |w: &mut crate::WorldState, quote| {
        w.apply_order(&rules, None, civ, Order::SellImprovement { city, quote })
    };
    assert_eq!(sell(&mut w, shown[0]), OrderResult::ImprovementSold(3));
    assert_eq!(w.treasury[usize::from(civ)], gold + shown[0].income);
    let mut again = shown[1];
    again.treasury += shown[0].income;
    assert!(ask(&w, 6).is_err());
    assert!(matches!(sell(&mut w, again), OrderResult::Rejected(_)));
    w.start_turn(&rules);
    w.run_city_phase(&rules, city, &mut Default::default())
        .unwrap();
    assert!(ask(&w, 6).is_ok(), "the next turn it may sell again");
}

// The strike.

/// [`rules`](crate::native_ai::tests::rules) with a Fighter, a Helicopter, a Carrier and a ship that shoots at aircraft;
/// the type of the first.
fn air_rules() -> (Rules, u8) {
    let mut rules = crate::native_ai::tests::rules();
    let units = &mut rules.sections.get_mut("UNITS").unwrap().rows;
    // The last four types give their places: no more than eighty are allowed.
    let first = units.len() - 4;
    let rows = [
        "Fighter, nil, 1, 10., 1, 7a, 3d, 2h, 2f, 12, 0, 3, nil, 000000000010001",
        "Helicopter, nil, 1, 6., 0, 10a, 3d, 2h, 2f, 16, 0, 0, nil, 100000000000001",
        "Carrier, nil, 2, 5., 0, 1a, 9d, 4h, 2f, 32, 0, 2, nil, 000000010000001",
        "Cruiser, nil, 2, 5., 0, 6a, 6d, 3h, 2f, 16, 0, 2, nil, 110000000000001",
    ];
    for (i, row) in rows.iter().enumerate() {
        units[first + i] = row.split(',').map(|f| f.trim().to_string()).collect();
    }
    (rules, first as u8)
}

struct Sky {
    rules: Rules,
    fighter: u8,
    obs: Observation,
}

/// Our city at (4, 8), the enemy's 5, a major objective, at (12, 8), with one weak soldier in it.
fn sky() -> Sky {
    let (rules, fighter) = air_rules();
    let mut obs = field();
    obs.cities = vec![city(2, 1, 4, 8), city(5, 2, 12, 8)];
    closer(&mut obs).objectives = vec![(5, 3)];
    let mut s = Sky {
        rules,
        fighter,
        obs,
    };
    s.put(9, 2, 1, (12, 8), 0);
    s
}

impl Sky {
    fn put(&mut self, index: usize, owner: u8, type_id: u8, (x, y): (u16, u16), moves: u32) {
        self.obs.units.push(UnitView {
            index,
            type_id,
            owner,
            x,
            y,
            moves_left: moves * self.obs.movement_parts,
            veteran: false,
        });
        self.obs.units.sort_by_key(|u| u.index);
    }

    /// What the skill orders for one turn, carried out: an attack on the city is won.
    fn turn(&mut self, skill: &mut Strike) -> Vec<Order> {
        let mut given = Vec::new();
        while let Some(order) = skill.order(&self.obs) {
            given.push(order);
            assert!(given.len() < 60, "{given:?}");
            let parts = self.obs.movement_parts;
            let mut result = OrderResult::Moved;
            if let Order::Move { unit, to } = order {
                let foe = (self.obs.units.iter()).position(|u| u.owner != 1 && (u.x, u.y) == to);
                if let Some(i) = foe {
                    self.obs.units.remove(i);
                    result = OrderResult::Attacked { won: true };
                }
                let helicopter = self.fighter + 1;
                let u = self.obs.units.iter_mut().find(|u| u.index == unit).unwrap();
                if foe.is_none() {
                    (u.x, u.y) = to;
                }
                u.moves_left -= parts;
                let home =
                    (self.obs.cities.iter()).any(|c| c.owner == 1 && (c.x, c.y) == (u.x, u.y));
                if home || foe.is_some() && u.type_id == helicopter {
                    u.moves_left = 0;
                }
            }
            if let Order::OccupyCity { unit, city } = order {
                let c = self
                    .obs
                    .cities
                    .iter_mut()
                    .find(|c| c.index == city)
                    .unwrap();
                c.owner = 1;
                let u = self.obs.units.iter_mut().find(|u| u.index == unit).unwrap();
                (u.x, u.y, u.moves_left) = (c.x, c.y, 0);
            }
            self.obs.last_result = Some(result);
        }
        given
    }

    fn at(&self, unit: usize) -> (u16, u16) {
        let u = self.obs.units.iter().find(|u| u.index == unit).unwrap();
        (u.x, u.y)
    }
}

const CITY: (u16, u16) = (12, 8);

fn attacks(given: &[Order]) -> usize {
    let at = |o: &&Order| matches!(o, Order::Move { to, .. } if *to == CITY);
    given.iter().filter(at).count()
}

#[test]
fn a_fighter_strikes_and_is_home_the_same_day() {
    // Three steps there, the attack, three back: seven moves. With six it stays.
    for (moves, goes) in [(7, true), (6, false)] {
        let mut s = sky();
        let fighter = s.fighter;
        s.put(0, 1, fighter, (4, 8), moves);
        let given = s.turn(&mut Strike::new(&s.rules, 20));
        assert_eq!(attacks(&given), usize::from(goes), "{moves}: {given:?}");
        assert_eq!(s.at(0), (4, 8));
    }
    // A Carrier nearer to the city is a home too.
    let mut s = sky();
    let fighter = s.fighter;
    s.put(0, 1, fighter, (4, 8), 6);
    s.put(1, 1, fighter + 2, (8, 8), 0);
    assert_eq!(attacks(&s.turn(&mut Strike::new(&s.rules, 20))), 1);
    assert_eq!(s.at(0), (8, 8));
}

#[test]
fn it_attacks_at_the_chance_it_is_given_and_no_friend() {
    let given = |least: u8, change: &dyn Fn(&mut Sky)| {
        let mut s = sky();
        let fighter = s.fighter;
        s.put(0, 1, fighter, (4, 8), 10);
        change(&mut s);
        let given = s.turn(&mut Strike::new(&s.rules, least));
        assert_eq!(
            given.is_empty(),
            attacks(&given) == 0,
            "nobody goes for nothing"
        );
        attacks(&given)
    };
    let odds = |s: &Sky| {
        let of = |i: usize| s.obs.units.iter().find(|u| u.index == i).unwrap();
        Odds::new(&s.rules).chance(&s.obs, of(0), of(9), None)
    };
    let strong = |s: &mut Sky| {
        let i = s.obs.units.iter().position(|u| u.index == 9).unwrap();
        s.obs.units[i].type_id = s.fighter + 3;
    };
    let mut s = sky();
    let fighter = s.fighter;
    s.put(0, 1, fighter, (4, 8), 10);
    strong(&mut s);
    let chance = (odds(&s) * 100.) as u8;
    assert!((1..90).contains(&chance), "{chance}");
    assert_eq!(given(chance, &strong), 1);
    assert_eq!(given(chance + 1, &strong), 0);
    assert_eq!(given(1, &|s| closer(&mut s.obs).friends = vec![2]), 0);
}

/// It stays where it struck, takes the city on the next day, and only a helicopter does.
#[test]
fn a_helicopter_takes_the_empty_city() {
    let mut s = sky();
    let helicopter = s.fighter + 1;
    s.put(0, 1, helicopter, (4, 8), 6);
    let mut skill = Strike::new(&s.rules, 20);
    assert_eq!(attacks(&s.turn(&mut skill)), 1);
    assert_eq!(s.obs.cities[1].owner, 2);
    s.obs.turn += 1;
    s.obs.units[0].moves_left = 6 * s.obs.movement_parts;
    let take = Order::OccupyCity { unit: 0, city: 5 };
    assert!(s.turn(&mut skill).contains(&take));

    let mut s = sky();
    s.obs.units.clear();
    let fighter = s.fighter;
    s.put(0, 1, fighter, (10, 8), 10);
    let given = s.turn(&mut Strike::new(&s.rules, 20));
    assert!(!given.contains(&take) && attacks(&given) == 0, "{given:?}");
    assert_eq!(s.at(0), (4, 8), "home");
}

#[test]
fn a_refused_step_is_not_tried_again() {
    let mut s = sky();
    let fighter = s.fighter;
    s.put(0, 1, fighter, (4, 8), 10);
    let mut skill = Strike::new(&s.rules, 20);
    let Some(Order::Move { to, .. }) = skill.order(&s.obs) else {
        panic!()
    };
    s.obs.last_result = Some(OrderResult::Rejected("no"));
    let Some(Order::Move { to: other, .. }) = skill.order(&s.obs) else {
        panic!()
    };
    assert_ne!(to, other);
}

/// The odds from the air are those the engine fights with, wherever nothing is hidden.
#[test]
fn the_odds_in_the_air_are_the_engines() {
    let (rules, fighter) = air_rules();
    let plain = crate::native_ai::tests::rules();
    let mut w = crate::newgame::generate(Default::default(), &plain).unwrap();
    w.human_mask = 0;
    let (civ, foe) = (w.living_civs()[0], w.living_civs()[1]);
    let (x, y) = (w.units.iter().find(|u| u.owner == foe))
        .map(|u| (u.x, u.y))
        .unwrap();
    let template = w.units[0].clone();
    w.units.clear();
    let slot = w.create_city(&plain, foe, x, y).unwrap();
    let mut seen = 0;
    for in_city in [true, false] {
        if !in_city {
            w.cities[slot].city_id = 0;
        }
        // Rested, and with a third of a move left, which weakens the attack.
        for (by, left) in [
            (fighter, 30),
            (fighter, 1),
            (fighter + 1, 30),
            (fighter + 1, 1),
        ] {
            for (kind, veteran) in [
                (1, false),
                (1, true),
                (fighter, false),
                (fighter + 1, false),
                (fighter + 3, true),
            ] {
                let unit = |id, owner, type_id, veteran| {
                    let mut u = template.clone();
                    (u.id, u.owner, u.type_id, u.x, u.y) = (id, owner, type_id, x, y);
                    (u.veteran, u.orders, u.damage) = (veteran, if in_city { 2 } else { 0xff }, 0);
                    u.moves_left = left;
                    u
                };
                w.units = vec![unit(1, civ, by, false), unit(2, foe, kind, veteran)].into();
                let (nx, _) = w
                    .map
                    .stored_index(x + 2, y)
                    .map_or((x - 2, y), |_| (x + 2, y));
                w.units[0].x = nx;
                let mut obs = w.observe(&rules, civ, None);
                obs.closer = field().closer;
                obs.cities.retain(|c| c.index != slot);
                let i = obs.index(x.into(), y.into()).unwrap();
                obs.seen[i] = Some(TileView {
                    terrain: w.map.terrain[w.map.stored_index(x, y).unwrap()],
                    river: w.map.river[w.map.stored_index(x, y).unwrap()],
                    special: false,
                    road: false,
                    rail: false,
                });
                if in_city {
                    obs.cities.push(city(slot, foe, x, y));
                }
                let find = |i: usize| obs.units.iter().find(|u| u.index == i);
                let (Some(a), Some(d)) = (find(0), find(1)) else {
                    continue;
                };
                let ours = Odds::new(&rules).chance(&obs, a, d, None);
                let mut won = 0;
                for seed in 0..400 {
                    let mut trial = w.clone();
                    trial.combat_rng = crate::combat::CrtRand::new(seed * 7919 + 1);
                    won += i32::from(trial.attack(&rules, 0, x, y).unwrap().outcome.attacker_won);
                }
                let theirs = f64::from(won) / 400.;
                assert!(
                    (ours - theirs).abs() < 0.09,
                    "{by} {left} on {kind} {in_city}: {ours} {theirs}"
                );
                seen += 1;
            }
        }
    }
    assert!(seen >= 36, "{seen}");
}

/// Of targets worth the same, the same one is chosen every time.
#[test]
fn the_same_board_gets_the_same_orders() {
    let play = || {
        let mut s = sky();
        let fighter = s.fighter;
        s.obs.units.clear();
        for i in 0..12 {
            s.put(
                20 + i,
                2,
                1,
                (8 + 2 * (i as u16 % 4), 2 + 4 * (i as u16 / 4)),
                0,
            );
        }
        for i in 0..3 {
            s.put(i, 1, fighter, (4, 8), 10);
        }
        s.turn(&mut Strike::new(&s.rules, 20))
    };
    let first = play();
    assert!(first.len() > 6);
    for _ in 0..20 {
        assert_eq!(play(), first);
    }
}
