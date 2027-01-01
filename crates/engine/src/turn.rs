//! Headless round loop. Surface cities use the decoded growth, allocation,
//! collection, production, support and end-of-city mood sequence in
//! `crate::city_phase`; each civ's cities run in descending slot order.
//!
//! Civ scheduling (0..7, after player orders), initial transient city context,
//! and turn-event dispatch are engine policy. This is not a complete original
//! round/PRNG replay: non-surface maps, cargo loss and Trireme loss at sea,
//! and settler-job planning remain separate (boarding and carrying are
//! `crate::transport`). The original AI's production choices are opt-in. Pollution and
//! global warming run where the original has them (`crate::pollution`).

use tot_kit::Rules;

use crate::effects::Applied;
use crate::events::{Ctx, Effect, EventEngine};
use crate::WorldState;

/// What one [`WorldState::run_turn`] did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TurnSummary {
    /// The turn number after advancing.
    pub turn: i16,
    /// Cities that grew / starved this turn (indices).
    pub grew: Vec<usize>,
    pub famined: Vec<usize>,
    pub destroyed_cities: Vec<usize>,
    pub disbanded_units: Vec<usize>,
    pub revolutions: Vec<u8>,
    /// Turn events fired, with what applying them did.
    pub events: Vec<(Effect, Applied)>,
    /// What city production completed: (city index, item).
    pub built: Vec<(usize, crate::production::Built)>,
    /// (civ, advance) discoveries from this turn's city science.
    pub discoveries: Vec<(u8, usize)>,
    pub city_accounts: Vec<(usize, crate::treasury::CityAccount)>,
    /// New unit slots from the original round-end barbarian arrival phase.
    pub barbarian_arrivals: Vec<usize>,
    /// What human civs' cities polluted or blew up, by city index.
    pub pollution: Vec<(usize, crate::pollution::CityPollution)>,
    /// What persons' cities have to say, by city index; one that is gone since says why.
    pub told: Vec<(usize, crate::city_told::CityTold)>,
    /// The round close's warming step, one entry per map kept.
    pub warming: Vec<crate::pollution::MapWarming>,
}

#[cfg(test)]
thread_local! {
    /// The city turns of the test that runs: the turn, the civ, and its gold as its cities' work begins.
    pub(crate) static WORKED: std::cell::RefCell<Vec<(i16, u8, i32)>> = const { std::cell::RefCell::new(Vec::new()) };
}

impl WorldState {
    /// Run one full turn; see the module docs for what it covers.
    pub fn run_turn(&mut self, rules: &Rules, events: Option<&mut EventEngine>) -> TurnSummary {
        if self.game_over.is_some() {
            return TurnSummary {
                turn: self.turn,
                ..Default::default()
            };
        }
        let sum = self.city_passes(rules);
        self.finish_round(rules, events, sum, true)
    }

    /// The city passes of all civs, the first part of a round's end.
    pub(crate) fn city_passes(&mut self, rules: &Rules) -> TurnSummary {
        self.production_context = None;
        let mut sum = TurnSummary::default();
        let mut food_routes = crate::city_phase::FoodRouteState::default();
        // Preserve the existing headless scheduler's all-cities round close.
        for civ in 0..8 {
            self.begin_production_round(civ);
            self.civ_city_phases(rules, civ, &mut food_routes, &mut sum, true);
            self.finish_civ_pass(rules, civ);
        }
        sum
    }

    /// Shared round-close mechanics after the scheduled city passes, without the look at the
    /// deadline between the two rounds ([`crate::deadline`]).
    pub(crate) fn finish_round(
        &mut self,
        rules: &Rules,
        mut events: Option<&mut EventEngine>,
        sum: TurnSummary,
        reset_movement: bool,
    ) -> TurnSummary {
        let sum = self.close_round(rules, events.as_deref_mut(), sum);
        self.open_round(rules, events, sum, reset_movement, false)
    }

    /// The end of a round, up to the new turn number (`0x4702fc`).
    pub(crate) fn close_round(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        mut sum: TurnSummary,
    ) -> TurnSummary {
        self.turn_begun = 0;
        sum.events = self.settle_city_news(rules, events);
        // The original counts a civ in its own strategy pass alone; the civs that had one keep it.
        let own = self.own_counts();
        self.refresh_city_statistics();
        self.refresh_landmass_flags(rules);
        self.keep_own_counts(own);
        sum.barbarian_arrivals = self.barbarian_arrivals(rules);
        // `0x4702fc`: the arrivals (`0x46e6cd`), the warming (`0x46fa3e`), the power ranking
        // (`0x46de84`), then the turn number; before turn 1 only the number.
        if self.turn != 0 {
            let watch = crate::pollution::Watch {
                civ: self.human_mask.trailing_zeros().min(7) as u8,
                quiet: self.human_mask == 0,
            };
            sum.warming = self.global_warming(watch).0;
            self.refresh_power();
            self.after_the_ranking();
        }
        self.advance_turn();
        sum
    }

    /// The start of the next round: its events, then the movement. `counted`: as for [`Self::round_events`].
    pub(crate) fn open_round(
        &mut self,
        rules: &Rules,
        events: Option<&mut EventEngine>,
        mut sum: TurnSummary,
        reset_movement: bool,
        counted: bool,
    ) -> TurnSummary {
        if let Some(ev) = events {
            sum.events.extend(self.round_events(rules, ev, counted));
        }
        if reset_movement && self.game_over.is_none() {
            self.start_turn(rules);
        }
        sum.turn = self.turn;
        sum
    }

    /// The events of a round's start (`0x474516..0x47456f`, `tools/scenario_opening_check.py`): the
    /// lapse of `@AND`, the DELAYs, TURN, TURNINTERVAL, RANDOMTURN, RECEIVEDTECHNOLOGY, CHECKFLAG. With `counted` the first
    /// two are done ([`Self::put_off_events`]); else all of it is found before any is done, as games without scripts have it.
    pub(crate) fn round_events(
        &mut self,
        rules: &Rules,
        ev: &mut EventEngine,
        counted: bool,
    ) -> Vec<(crate::events::Effect, crate::effects::Applied)> {
        let ctx = Ctx {
            turn: Some(self.turn as i32),
            ..Default::default()
        };
        self.brief(ev);
        let (known, alive, future) = self.event_advances();
        let rng = &mut self.combat_rng;
        let mut roll = |n: i32| crate::events::random_turn_roll(n, &mut || rng.rand());
        let knows = |c: usize, a: usize| match a {
            usize::MAX => alive[c],
            _ => known[c].get(a).copied().unwrap_or(false),
        };
        let effects = match counted {
            true => ev.turn_events(&ctx, &mut roll, &knows, &|c: usize| future[c]),
            false => ev.turn_start(&ctx, &mut roll, &knows, &|c: usize| future[c]),
        };
        let applied = self.apply_effects(rules, &effects);
        effects.into_iter().zip(applied).collect()
    }

    /// What was put off until the round that starts.
    pub(crate) fn put_off_events(
        &mut self,
        rules: &Rules,
        ev: &mut EventEngine,
    ) -> Vec<(crate::events::Effect, crate::effects::Applied)> {
        self.brief(ev);
        let effects = ev.put_off_until_now();
        let applied = self.apply_effects(rules, &effects);
        effects.into_iter().zip(applied).collect()
    }

    /// The civ's treasury limits and unit upkeep ([`crate::upkeep`]), then city processing for
    /// it in descending slot order (0x470aa5..0x470b69), one map after another (static, `0x470a95`, `0x470c88`).
    /// The caller owns the scheduling boundary and carries food-route state
    /// across calls when they belong to the same pass.
    ///
    /// This is the staged scenario rounds' entry. It keeps the pass without pollution
    /// ([`WorldState::city_phase`]), whose random draws would move their recorded results.
    pub(crate) fn run_civ_city_phases(
        &mut self,
        rules: &Rules,
        civ: u8,
        food_routes: &mut crate::city_phase::FoodRouteState,
        sum: &mut TurnSummary,
    ) {
        self.civ_city_phases(rules, civ, food_routes, sum, false);
    }

    pub(crate) fn civ_city_phases(
        &mut self,
        rules: &Rules,
        civ: u8,
        food_routes: &mut crate::city_phase::FoodRouteState,
        sum: &mut TurnSummary,
        pollution: bool,
    ) {
        #[cfg(test)]
        WORKED.with_borrow_mut(|all| {
            all.push((self.turn, civ, self.treasury[usize::from(civ & 7)]));
        });
        // The civ's turn start (`0x4725c8`) limits its treasury, then runs its
        // unit upkeep (`0x471cdf`) just before the city pass (`0x4709d1`).
        self.limit_treasury(civ);
        self.unit_upkeep(rules, civ);
        self.clear_airlift_marks(civ);
        let mut pass: Vec<usize> = (0..self.cities.len()).rev().collect();
        if self.map.maps() > 1 {
            pass.sort_by_key(|&k| crate::several_maps::map_of(self.cities[k].y));
        }
        for k in pass {
            if self.cities[k].owner & 15 != u16::from(civ) {
                continue;
            }
            self.scripts.forget(crate::scripts::Whom::Game);
            let Some(city) = self.city_phase(rules, k, food_routes, pollution) else {
                continue;
            };
            if city.grew {
                sum.grew.push(k);
            }
            if city.famined {
                sum.famined.push(k);
            }
            sum.told.extend(city.told.into_iter().map(|t| (k, t)));
            if city.destroyed {
                sum.destroyed_cities.push(k);
                continue;
            }
            if let Some(built) = city.built {
                sum.built.push((k, built));
            }
            if let Some(discovery) = city.discovery {
                sum.discoveries.push(discovery);
            }
            sum.disbanded_units.extend(city.disbanded);
            if city.revolution {
                sum.revolutions.push(civ);
            }
            if city.pollution != Default::default() {
                sum.pollution.push((k, city.pollution));
            }
            sum.city_accounts.push((k, city.account));
        }
        if civ == 0 {
            self.count_barbarians(rules);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests_support::synthetic_save;

    const RULES: &str = "@COSMIC\n3 ; road\n2 ; trireme\n2 ; food each citizen eats\n\
10 ; rows in food box\n10 ; rows in shield box\n1 ; settlers eat (low)\n2 ; settlers eat (high)\n\
@UNITS\nSettlers, nil, 0, 1., 0, 0a, 1d, 1h, 1f, 3, 0, 5, nil, 000000000000000\n\
Warriors, nil, 0, 1., 0, 1a, 1d, 1h, 1f, 1, 0, 1, nil, 000000000000000\n\
@TERRAIN\nDesert, 1, 1, 0, 1, 0\nGrassland, 1, 1, 2, 0, 0\n";

    const EVENTS: &str = "@IF\nRANDOMTURN\ndenominator=2\n@THEN\nCREATEUNIT\nunit=Warriors\n\
owner=Testers\nveteran=no\nhomecity=NONE\nlocations\n4,2\nendlocations\n@ENDIF\n\
@IF\nTURN\nturn=10\n@THEN\nCHANGEMONEY\nreceiver=Testers\namount=7\n@ENDIF\n";

    fn run(seed: u64, turns: usize) -> (Vec<u64>, WorldState) {
        let rules = tot_kit::parse_rules(RULES);
        let mut ev = EventEngine::new(tot_kit::parse_events(EVENTS).unwrap());
        let mut w = crate::boot(&synthetic_save(), seed);
        w.start_turn(&rules);
        let mut sums = vec![w.checksum()];
        for _ in 0..turns {
            w.run_turn(&rules, Some(&mut ev));
            sums.push(w.checksum());
        }
        (sums, w)
    }

    /// Asset-free 50-turn run (the CI half of T1-9): same seed ⇒ identical
    /// fingerprints every turn; a different seed changes the RANDOMTURN
    /// rolls and therefore the world.
    #[test]
    fn fifty_turns_are_deterministic() {
        let (a, wa) = run(7, 50);
        let (b, _) = run(7, 50);
        assert_eq!(a, b);
        let (c, _) = run(8, 50);
        assert_ne!(a.last(), c.last(), "seed reaches the RANDOMTURN rolls");
        assert_eq!(wa.turn, 51);
        // TURN turn=10: +7 once
        assert_eq!(wa.treasury[1], 7);
        // RANDOMTURN 1-in-2 over 50 turns created Warriors at (4,2)
        let created = wa.units.iter().filter(|u| (u.x, u.y) == (4, 2)).count();
        assert!((10..=40).contains(&created), "{created}");
    }

    /// Growth reads the starting box; current food is collected afterwards.
    #[test]
    fn growth_precedes_current_food_collection() {
        let mut w = crate::boot(&synthetic_save(), 7);
        let rules = tot_kit::parse_rules("@TERRAIN\nDesert,1,1,0,0,0\nPlains,1,1,4,0,0\n");
        w.human_mask = 2;
        w.governments[1] = 2;
        let c = &mut w.cities[1];
        c.city_id = 1;
        c.food_box = 19;
        c.worked = (1 << 20) | (1 << 26);
        let first = w.run_turn(&rules, None);
        assert!(!first.grew.contains(&1));
        assert_eq!((w.cities[1].size, w.cities[1].food_box), (1, 21));
        let second = w.run_turn(&rules, None);
        assert!(second.grew.contains(&1));
        assert_eq!((w.cities[1].size, w.cities[1].food_box), (2, 0));
    }

    /// Every begun scenario and every later round of `tools/scenario_opening_check.py`: the events
    /// that ran, by what they paid, and the draws.
    #[test]
    fn native_scenario_opening_vectors() {
        let (mut rounds, mut drawn) = (0, 0);
        for line in include_str!("../../../docs/evidence/scenario-opening-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split('\t').collect();
            if f[0] == "resumed" {
                assert_eq!((f[5], f[2]), ("-", f[7]), "{line}");
                continue;
            }
            let text = f[4].trim_matches('"').replace("\\n", "\n");
            let mut events = EventEngine::new(tot_kit::parse_events(&text).unwrap());
            let mut w = crate::boot(&synthetic_save(), 0);
            w.turn = f[1].parse().unwrap();
            w.combat_rng = crate::combat::CrtRand::new(f[2].parse().unwrap());
            let knowing: u8 = f[3].parse().unwrap();
            let names = ["Reds", "Blues", "Greens", "Four", "Five", "Six", "Seven"];
            let civ = w.civs[0].clone();
            w.civs = (1..8)
                .map(|id| {
                    let mut c = civ.clone();
                    (c.id, c.plural) = (id, names[usize::from(id) - 1].into());
                    c
                })
                .collect();
            let unit = w.units[0].clone();
            w.units = (1..8)
                .map(|owner| {
                    let mut u = unit.clone();
                    (u.owner, u.id) = (owner, 100 + u32::from(owner));
                    u
                })
                .collect();
            w.treasury = [1000; 8];
            w.techs = std::array::from_fn(|c| {
                let mut known = [0; 32];
                known[0] = (knowing >> c & 1) << 5;
                known
            });
            w.round_events(&tot_kit::parse_rules(RULES), &mut events, false);
            let gold: Vec<String> = w.treasury[1..].iter().map(|g| g.to_string()).collect();
            assert_eq!(gold.join(","), f[6], "{line}");
            assert_eq!(w.combat_rng.state().to_string(), f[7], "{line}");
            rounds += 1;
            drawn += usize::from(f[2] != f[7]);
        }
        assert!(rounds > 900 && drawn > 500, "{rounds} {drawn}");
    }
}
