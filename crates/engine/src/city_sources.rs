//! What each figure of an own city is made of, for the client's "where does this number come from". It calculates nothing
//! anew that the game goes by: every part is taken from the routines that make the figure ([`WorldState::city_output`],
//! [`WorldState::split_city_trade`]), and the tests hold the parts' sum to the figure itself.
use crate::WorldState;
use tot_kit::Rules;

const PALACE: usize = 1;
const COURTHOUSE: usize = 7;
const FACTORY: usize = 15;
const MFG_PLANT: usize = 16;
const POWER_PLANTS: [usize; 4] = [19, 20, 21, 29];
const HOOVER_DAM: usize = 22;
const COMMUNISM: u8 = 3;
const FUNDAMENTALISM: u8 = 4;

/// Why a figure has a part. Buildings go by their number in the Rules, wonders by theirs from 40 on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// The squares the citizens work, and the city's own.
    Squares,
    /// Trade routes, or a route's food.
    Routes,
    /// So many citizens eat.
    Citizens(i32),
    /// So many units of settlers eat.
    Settlers(i32),
    /// Lost for the way to the capital, so far as it counts; and whether a courthouse or palace halves it.
    Corruption { distance: i32, halved: bool },
    /// The same of shields.
    Waste { distance: i32, halved: bool },
    /// So many units cost shields.
    Support(i32),
    /// The rate's share of the trade, in tenths.
    Rate(i32),
    /// So many specialists.
    Specialists(i32),
    /// What these buildings and wonders add together.
    Buildings(Vec<u8>),
    /// Tithes under fundamentalism.
    Tithes,
    /// What a government takes away.
    Government,
    /// Capitalization turns shields into gold.
    Capitalization,
    /// The scenario's scripts.
    Scripts,
}

pub type Parts = Vec<(Why, i32)>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CitySources {
    /// What comes in, and what is left of it: the parts add up to the surplus.
    pub food: Parts,
    pub shields: Parts,
    pub trade: Parts,
    pub taxes: Parts,
    pub luxuries: Parts,
    pub science: Parts,
    /// Of the ordinary improvements that cost gold: number and gold a turn.
    pub upkeep: Vec<(u8, i32)>,
}

impl CitySources {
    pub fn sum(parts: &Parts) -> i32 {
        parts.iter().map(|p| p.1).sum()
    }

    /// The part with this reason, 0 without one.
    pub fn part(parts: &Parts, why: impl Fn(&Why) -> bool) -> i32 {
        parts.iter().filter(|p| why(&p.0)).map(|p| p.1).sum()
    }
}

/// Parts of nothing are left out.
fn told(parts: impl IntoIterator<Item = (Why, i32)>) -> Parts {
    parts.into_iter().filter(|p| p.1 != 0).collect()
}

impl WorldState {
    /// Of a live city of `civ` on the first map; nothing of others.
    pub fn city_sources(&self, rules: &Rules, civ: u8, index: usize) -> Option<CitySources> {
        let city = self.cities.get(index)?;
        if civ >= 8 || city.city_id == 0 || city.owner & 15 != u16::from(civ) || city.map_id != 0 {
            return None;
        }
        let government = self.governments[usize::from(civ)];
        let has = |b: usize| city.has_building(b);
        let output = self.city_output(rules, index);
        let ([food, shields, trade], _) = self.scripted_yield(rules, index);

        // Food (`0x4c45ff`): two for a citizen, and what settlers eat.
        let own = |u: &&crate::Unit| u.id != 0 && u.owner == civ && usize::from(u.home) == index;
        let role = |u: &crate::Unit| rules.unit_role(usize::from(u.type_id)).unwrap_or(0);
        let settlers = self.units.iter().filter(own).filter(|u| role(u) == 5);
        let settlers = settlers.count() as i32;
        let citizens = i32::from(city.size);
        let each = rules.cosmic_settler_food(government > 2) as i32;
        let food = told([
            (Why::Squares, food),
            (Why::Routes, output.food - food),
            (
                Why::Citizens(citizens),
                -citizens * rules.cosmic_food_per_citizen() as i32,
            ),
            (Why::Settlers(settlers), -settlers * each),
        ]);

        let halved = has(COURTHOUSE) || has(PALACE);
        let distance = match government {
            COMMUNISM => rules.cosmic_row(16).unwrap_or(0) as i32,
            _ => self.capital_distance(index),
        };

        // Shields: the plants multiply what the squares give (`0x4c3919`), then waste, then the units.
        let factories = 2 * i32::from(has(FACTORY)) + 2 * i32::from(has(MFG_PLANT));
        let plant = POWER_PLANTS.iter().find(|&&b| has(b)).map(|&b| b as u8);
        let dam = self.has_active_wonder(rules, civ, HOOVER_DAM);
        let plant = plant.or(dam.then_some(40 + HOOVER_DAM as u8));
        let powered = match plant {
            Some(_) => 2.min(factories),
            None => 0,
        };
        let made = [FACTORY, MFG_PLANT].into_iter().filter(|&b| has(b));
        let made: Vec<u8> = made.map(|b| b as u8).collect();
        let support = self.unit_support(rules, index);
        let kept = [
            (Why::Squares, shields),
            (Why::Buildings(made), shields * factories / 4),
            (
                Why::Buildings(plant.into_iter().collect()),
                shields * powered / 4,
            ),
            (Why::Waste { distance, halved }, -output.waste),
        ];
        let before: i32 = kept.iter().map(|k| k.1).sum();
        let paying = self.city_info(rules, civ, index);
        let paying = paying.map_or(0, |i| {
            let costs = |u: &&crate::city_info::CityUnitInfo| u.shields.is_some_and(|n| n > 0);
            i.supported.iter().filter(costs).count() as i32
        });
        let shields = told(kept.into_iter().chain([
            (Why::Scripts, output.shields - before),
            (Why::Support(paying), -support),
        ]));
        let net = Self::net(output.shields, support);

        // Trade, and what the rates make of it (`0x4c3f0c`).
        let routes: i32 = if city.route_count > 0 {
            let source = self.pre_route_trade(rules, index);
            self.trade_route_income(rules, index, source).iter().sum()
        } else {
            0
        };
        let kept = trade + routes - output.corruption;
        let trade = told([
            (Why::Squares, trade),
            (Why::Routes, routes),
            (Why::Corruption { distance, halved }, -output.corruption),
            (Why::Scripts, output.trade - kept),
        ]);
        let [taxes, luxuries, science] = self.finance_sources(rules, index, output.trade, net);
        // Nobody pays under anarchy (`0x4ca7b8`).
        let upkeep = (1..36).filter(|&id| government != 0 && has(id));
        let upkeep = upkeep.map(|id| (id as u8, self.improvement_upkeep(rules, civ, id)));
        Some(CitySources {
            food,
            shields,
            trade,
            taxes,
            luxuries,
            science,
            upkeep: upkeep.filter(|u| u.1 != 0).collect(),
        })
    }

    fn net(shields: i32, support: i32) -> i32 {
        (shields - support).max(0)
    }

    /// Taxes, luxuries and science in the steps of [`WorldState::split_city_trade`].
    fn finance_sources(&self, rules: &Rules, index: usize, trade: i32, net: i32) -> [Parts; 3] {
        let city = &self.cities[index];
        let civ = usize::from(city.owner & 15);
        let has = |b: usize| city.has_building(b);
        let whole = self.split_city_trade(rules, index, trade, net);
        let fundamentalist = self.governments[civ] == FUNDAMENTALISM;
        let (science_rate, tax_rate) = (
            i32::from(self.science_rates[civ]),
            i32::from(self.tax_rates[civ]),
        );
        let trade = trade.max(0);
        let luxury_rate = 10 - science_rate - tax_rate;
        let mut luxuries = ((trade * luxury_rate + 4) / 10).clamp(0, trade);
        let science_rate = match fundamentalist {
            true => science_rate.min(rules.cosmic_row(21).unwrap_or(5) as i32),
            false => science_rate,
        };
        let mut science = ((trade * science_rate + 4) / 10).clamp(0, trade - luxuries);
        let taxes = trade - science - luxuries;
        if fundamentalist && self.human_mask & (1 << civ) == 0 {
            science += luxuries;
            luxuries = 0;
        }
        let [entertainers, collectors, scientists] = crate::citizens::specialist_counts(
            city.worked,
            city.specialists,
            self.mood_as_original(),
        );
        let markets: Vec<u8> = ([5, 10, 22].into_iter().filter(|&b| has(b)))
            .map(|b| b as u8)
            .collect();
        let owns = |w: usize| self.has_active_wonder(rules, civ as u8, w);
        let here = |w: usize| self.active_wonder_city(rules, w) == Some(index);
        let schools = [6, 12, 26].into_iter().filter(|&b| has(b));
        let mut schools: Vec<u8> = schools.map(|b| b as u8).collect();
        if !has(26) && owns(26) {
            schools.push(40 + 26);
        }
        let newton = (here(16) && !schools.is_empty()).then_some(40 + 16);
        schools.extend(newton);
        schools.extend(here(11).then_some(40 + 11));
        let gold = match city.building {
            -39 => net.max(0),
            _ => 0,
        };
        let tithes = match fundamentalist {
            true => self.tithes(rules, index),
            false => 0,
        };
        let less = match fundamentalist {
            true => (science + 3 * scientists) * rules.cosmic_row(17).unwrap_or(50) as i32 / 100,
            false => 0,
        };
        // Whatever is still missing to the figure is what the buildings add.
        let with = |parts: Vec<(Why, i32)>, buildings: Vec<u8>, whole: i32| {
            let so_far: i32 = parts.iter().map(|p| p.1).sum();
            let added = (Why::Buildings(buildings), whole - so_far);
            told(parts.into_iter().chain([added]))
        };
        [
            with(
                vec![
                    (Why::Rate(tax_rate), taxes),
                    (Why::Specialists(collectors), 3 * collectors),
                    (Why::Tithes, tithes),
                    (Why::Capitalization, gold),
                ],
                markets.clone(),
                whole.taxes,
            ),
            with(
                vec![
                    (Why::Rate(luxury_rate), luxuries),
                    (Why::Specialists(entertainers), 2 * entertainers),
                ],
                markets,
                whole.luxuries,
            ),
            with(
                vec![
                    (Why::Rate(science_rate), science),
                    (Why::Specialists(scientists), 3 * scientists),
                    (Why::Government, -less),
                ],
                schools,
                whole.science,
            ),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::Observation;

    /// The figures the parts belong to: food surplus, net shields, trade, taxes, luxuries, science.
    fn figures(w: &WorldState, rules: &Rules, o: &Observation) -> Vec<(usize, [i32; 6])> {
        let one = |e: &crate::player::CityEconomyView| {
            let trade = w.city_output(rules, e.index).trade;
            let f = e.finance;
            let all = [
                e.food_surplus,
                e.net_shields,
                trade,
                f.taxes,
                f.luxuries,
                f.science,
            ];
            (e.index, all)
        };
        o.city_economy.iter().map(one).collect()
    }

    fn check(w: &WorldState, rules: &Rules, whose: &str) -> usize {
        let mut n = 0;
        for civ in 0..8 {
            let o = w.observe(rules, civ, None);
            let told: std::collections::BTreeMap<usize, i32> =
                o.city_economy.iter().map(|e| (e.index, e.upkeep)).collect();
            for (city, want) in figures(w, rules, &o) {
                let s = w.city_sources(rules, civ, city).unwrap();
                let all = [
                    &s.food,
                    &s.shields,
                    &s.trade,
                    &s.taxes,
                    &s.luxuries,
                    &s.science,
                ];
                let got = all.map(CitySources::sum);
                assert_eq!(got, want, "{whose}: city {city} of civ {civ}: {s:?}");
                // A part of buildings names at least one, and only what is there.
                for (why, n) in all.into_iter().flatten() {
                    if let Why::Buildings(b) = why {
                        assert!(!b.is_empty(), "{whose}: {n} from nowhere: {s:?}");
                    }
                }
                // The observation has the upkeep of persons alone.
                if w.human_mask >> civ & 1 != 0 {
                    let upkeep: i32 = s.upkeep.iter().map(|u| u.1).sum();
                    assert_eq!(upkeep, told[&city], "{whose}: city {city}: {s:?}");
                }
                n += 1;
            }
        }
        n
    }

    /// The parts add up in every city of all installed scenarios, under each government, with and without rates for
    /// luxuries, with specialists, and with all buildings.
    #[test]
    fn the_parts_add_up_to_the_figures_in_every_scenario() {
        let Ok(home) = std::env::var("CIVTOT_HOME") else {
            return;
        };
        let home = std::path::Path::new(&home);
        let mut files = Vec::new();
        let mut folders = vec![home.to_path_buf()];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = entry.path();
                let name = path.to_string_lossy().to_lowercase();
                if path.is_dir() {
                    folders.push(path);
                } else if name.ends_with(".scn") {
                    files.push(path);
                }
            }
        }
        let mut seen = 0;
        for path in files {
            let own = path.with_file_name("Rules.txt");
            let own = own.exists().then_some(own);
            let rules = own.unwrap_or_else(|| home.join("Rules.txt"));
            let (Ok(save), Ok(text)) = (std::fs::read(&path), std::fs::read(rules)) else {
                continue;
            };
            let file = path.display();
            let Ok(save) = tot_kit::parse_sav(&save) else {
                continue;
            };
            let rules = tot_kit::parse_rules(&tot_kit::latin1(&text));
            let mut w = crate::boot(&save, 1);
            seen += check(&w, &rules, &file.to_string());
            for government in 0..8 {
                let government = government % 7;
                w.governments = [government; 8];
                w.human_mask = if government % 2 == 0 { 0xff } else { 0 };
                w.science_rates = [3 + government % 3; 8];
                w.tax_rates = [2; 8];
                for (i, c) in w.cities.iter_mut().enumerate() {
                    c.specialists = 0x1b1b_1b1b_u32.rotate_left(i as u32);
                    c.worked = c.worked & 0x03ff_ffff | (i as u32 % 7) << 26;
                    c.building = if i % 3 == 0 { -39 } else { 1 };
                    if government % 2 == 1 {
                        c.buildings = [0xff; 5];
                    }
                }
                seen += check(&w, &rules, &format!("{file} under {government}"));
            }
        }
        assert!(seen > 1000, "{seen} cities");
    }

    #[test]
    fn nothing_is_told_of_the_cities_of_others() {
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.cities[1].owner = 2;
        w.cities[1].city_id = 7;
        let rules = Rules::default();
        assert!(w.city_sources(&rules, 1, 1).is_none());
        assert!(w.city_sources(&rules, 1, usize::MAX).is_none());
        assert!(w.city_sources(&rules, 2, 1).is_some());
    }
}
