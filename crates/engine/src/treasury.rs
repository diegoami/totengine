//! City income and upkeep (`0x4c9d58`, `0x4ca5ae`, `0x4ca6e0`).
//! The original city-turn caller charges upkeep only to human-mask civs.

use crate::WorldState;
use tot_kit::Rules;

/// The correction ([`WorldState::corrections`]) by which the barbarians' cities pay no taxes: `0x4c998e`, which credits
/// them after disorder and before celebration, ends at once for owner 0 (`0x4c99af`). In older games they pay.
pub(crate) const UNTAXED_BARBARIANS: u32 = 2097152;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CityAccount {
    pub income: i32,
    pub maintenance: i32,
    pub sold: Vec<usize>,
}

/// Original per-improvement upkeep, after resolving the Barracks techs.
pub fn upkeep(
    base: i32,
    improvement: usize,
    difficulty: u8,
    barracks_techs: [bool; 2],
    smith: bool,
    government: u8,
) -> i32 {
    let mut cost = base;
    if improvement == 2 {
        if difficulty < 2 && cost != 0 {
            cost -= 1;
        }
        cost += barracks_techs.into_iter().filter(|v| *v).count() as i32;
    }
    if cost == 1 && smith {
        cost = 0;
    }
    if government == 4 && [4, 11, 14].contains(&improvement) {
        cost = 0;
    }
    cost
}

impl WorldState {
    /// What a civ's turn start leaves of its treasury (`0x472663..0x472714` in `0x4725c8`,
    /// `tools/treasury_limit_check.py`): at most 30,000; 30,000 too for a debt below
    /// -16,384 (`0xffffc000`); nothing for any other debt. The barbarians are a civ like the
    /// others here.
    pub(crate) fn limit_treasury(&mut self, civ: u8) {
        if let Some(gold) = self.treasury.get_mut(usize::from(civ)) {
            *gold = match *gold {
                30_001.. | ..=-16_385 => 30_000,
                -16_384..=-1 => 0,
                kept => kept,
            };
        }
    }

    pub fn improvement_upkeep(&self, rules: &Rules, civ: u8, improvement: usize) -> i32 {
        let c = civ as usize;
        if c >= 8 {
            return 0;
        }
        let knows = |t: usize| c != 0 && t != 89 && self.techs[c][t / 8] & (1 << (t % 8)) != 0;
        // Rules loader 0x413146 marks a tech unavailable when its first
        // prerequisite is `no`. The Barracks lookup follows that disabled
        // entry's first prerequisite (-2), for which 0x49c820 returns false.
        let second_barracks_tech = rules
            .section("CIVILIZE")
            .and_then(|s| s.rows.get(53))
            .and_then(|r| r.get(3))
            .is_some_and(|p| p != "no")
            && knows(53);
        upkeep(
            rules.improvement_upkeep(improvement).unwrap_or(0) as u8 as i32,
            improvement,
            self.difficulty,
            [knows(35), second_barracks_tech],
            self.has_active_wonder(rules, civ, 17),
            self.governments[c],
        )
    }

    /// Credit this evaluation's taxes, then charge existing improvements
    /// in ID order. Unaffordable upkeep clamps the balance to zero, removes
    /// that improvement and refunds its full production cost, as original
    /// 0x4ca7b8..0x4ca85d does. The UI notification has no engine effect.
    pub fn process_city_treasury(&mut self, rules: &Rules, idx: usize, taxes: i32) -> CityAccount {
        let Some(city) = self.cities.get(idx) else {
            return CityAccount::default();
        };
        let civ = (city.owner & 15) as usize;
        let untaxed = civ == 0 && self.corrections & UNTAXED_BARBARIANS != 0;
        if untaxed || self.governments[civ] == 0 {
            return CityAccount::default();
        }
        let income = if city.happy >= city.unhappy { taxes } else { 0 };
        self.treasury[civ] = self.treasury[civ].wrapping_add(income);
        let mut account = CityAccount {
            income,
            ..CityAccount::default()
        };
        if self.human_mask & (1 << civ) == 0 {
            return account;
        }
        let rows = self.shield_rows(rules, civ as u8);
        for building in 1..36 {
            if !self.cities[idx].has_building(building) {
                continue;
            }
            let cost = self.improvement_upkeep(rules, civ as u8, building);
            account.maintenance += cost;
            self.treasury[civ] = self.treasury[civ].wrapping_sub(cost);
            if self.treasury[civ] < 0 {
                self.cities[idx].buildings[building / 8] &= !(1 << (building % 8));
                self.treasury[civ] =
                    (rules.improvement_cost(building).unwrap_or(0) as i32).wrapping_mul(rows);
                account.sold.push(building);
            }
        }
        account
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The turn's own call: every civ's city pass begins with the limits, before its income.
    #[test]
    fn native_treasury_limit_vectors() {
        let mut world = crate::boot(&crate::tests_support::synthetic_save(), 1);
        world.cities.clear();
        world.units.clear();
        let list = |s: &str| -> Vec<i32> { s.split(',').map(|v| v.parse().unwrap()).collect() };
        let (mut cases, mut changed) = (0, [0; 2]);
        for line in include_str!("../../../docs/evidence/treasury-limit-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let (given, after) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = given.split(' ').collect();
            let civ: u8 = f[0].parse().unwrap();
            world.human_mask = f[1].parse().unwrap();
            world.treasury = list(f[2]).try_into().unwrap();
            let before = world.treasury;
            world.run_civ_city_phases(
                &tot_kit::parse_rules(""),
                civ,
                &mut Default::default(),
                &mut Default::default(),
            );
            assert_eq!(world.treasury.to_vec(), list(after), "{line}");
            cases += 1;
            changed[usize::from(civ != 0)] += usize::from(world.treasury != before);
        }
        assert_eq!(cases, 3000);
        assert!(changed[0] > 200 && changed[1] > 1500, "{changed:?}");
    }

    /// In a round of play each civ is limited once, before its own cities pay: this year's taxes
    /// may stand above the limit until the next turn start.
    #[test]
    fn a_round_limits_every_treasury_before_its_taxes() {
        let rules = tot_kit::parse_rules("@TERRAIN\nDesert,1,1,0,0,0\nPlains,1,1,4,0,3\n");
        let mut world = crate::boot(&crate::tests_support::synthetic_save(), 7);
        for city in &mut world.cities {
            city.city_id = 0;
        }
        let city = &mut world.cities[1];
        (city.city_id, city.owner, city.size) = (1, 1, 1);
        city.worked = (1 << 20) | (1 << 26);
        world.governments[1] = 2;
        (world.tax_rates[1], world.science_rates[1]) = (10, 0);
        let start = |gold: i32| {
            let mut w = world.clone();
            w.treasury = [gold; 8];
            w.run_turn(&rules, None);
            w.treasury
        };
        let taxes = start(100)[1] - 100;
        assert!(taxes > 0, "the city pays");
        for (gold, limited) in [
            (30_000, 30_000),
            (50_000, 30_000),
            (-5, 0),
            (-16_384, 0),
            (-16_385, 30_000),
        ] {
            let after = start(gold);
            assert_eq!(after[1], limited + taxes, "{gold}");
            for civ in [0, 2, 7] {
                assert_eq!(after[civ], limited, "civ {civ}, {gold}");
            }
        }
    }
    #[test]
    fn original_upkeep_vectors() {
        let mut count = 0;
        for line in include_str!("../../../docs/evidence/maintenance-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let v: Vec<i32> = line
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            assert_eq!(
                upkeep(
                    v[0],
                    v[1] as usize,
                    v[2] as u8,
                    [v[3] != 0, v[4] != 0],
                    v[5] != 0,
                    v[6] as u8
                ),
                v[7],
                "{line}"
            );
            count += 1;
        }
        assert_eq!(count, 128);
    }
    /// What the native cases of `tools/mood_transition_check.py` credit a treasury with, nothing where the owner is a
    /// barbarian. An older game pays them like anybody.
    #[test]
    fn native_credits_of_every_owner() {
        let rules = tot_kit::parse_rules("@IMPROVE\nNone,0,0,nil\n");
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let text = include_str!("../../../docs/evidence/mood-transition-vectors.txt");
        let (mut cases, mut spared) = (0, 0);
        for line in text.lines().filter(|l| !l.starts_with('#')) {
            let v: Vec<i32> = line.split(' ').map(|n| n.parse().unwrap()).collect();
            let (owner, government, taxes, native) = (v[1] as usize, v[2], v[12], v[18]);
            let mut w = base.clone();
            w.human_mask = 0;
            w.governments[owner] = government as u8;
            w.treasury[owner] = 0;
            let city = &mut w.cities[1];
            (city.owner, city.happy, city.unhappy) = (v[1] as u16, v[5] as u8, v[6] as u8);
            let mut old = w.clone();
            w.corrections = UNTAXED_BARBARIANS;
            assert_eq!(
                w.process_city_treasury(&rules, 1, taxes).income,
                native,
                "{line}"
            );
            assert_eq!(w.treasury[owner], native, "{line}");
            let paid = old.process_city_treasury(&rules, 1, taxes).income;
            assert!(paid == native || owner == 0 && paid == taxes, "{line}");
            (cases, spared) = (cases + 1, spared + usize::from(paid != native));
        }
        assert_eq!(cases, 2048);
        assert!(spared > 100, "{spared}");
    }

    #[test]
    fn maintenance_exemptions_and_bankruptcy_order() {
        let rules = tot_kit::parse_rules("@IMPROVE\nNone,0,0,nil\nPalace,10,0,nil\nBarracks,4,1,nil\nGranary,6,1,nil\nTemple,4,1,nil\n");
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        w.wonders = [-1; 28];
        w.techs = [[0; 13]; 8];
        w.governments[1] = 2;
        w.difficulty = 3;
        w.human_mask = 2;
        w.cities[1].owner = 1;
        w.cities[1].happy = 0;
        w.cities[1].unhappy = 1;
        w.cities[1].buildings = [0b11100, 0, 0, 0, 0];
        w.treasury[1] = 0;
        let account = w.process_city_treasury(&rules, 1, 50);
        assert_eq!(
            (account.income, account.maintenance, account.sold),
            (0, 3, vec![2])
        );
        assert_eq!(w.treasury[1], 38); // 40 refund pays the next two buildings.
        assert!(!w.cities[1].has_building(2));
        w.human_mask = 0;
        w.cities[1].unhappy = 0;
        let account = w.process_city_treasury(&rules, 1, 5);
        assert_eq!((account.income, account.maintenance), (5, 0));
        assert_eq!(w.treasury[1], 43);
        w.governments[1] = 0;
        assert_eq!(
            w.process_city_treasury(&rules, 1, 50),
            CityAccount::default()
        );
        assert_eq!(w.treasury[1], 43);
    }

    #[test]
    fn turns_credit_taxes_and_charge_upkeep_once() {
        let rules = tot_kit::parse_rules("@IMPROVE\nNone,0,0,nil\nPalace,10,0,nil\nBarracks,4,0,nil\nGranary,6,0,nil\nTemple,4,1,nil\n@TERRAIN\nDesert,1,1,0,0,0\nPlains,1,1,2,0,0\n");
        let mut w = crate::boot(&crate::tests_support::synthetic_save(), 1);
        for c in &mut w.cities {
            c.gross_food = 0;
        }
        w.wonders = [-1; 28];
        w.techs = [[0; 13]; 8];
        w.human_mask = 2;
        w.governments[1] = 2;
        w.difficulty = 3;
        w.treasury[1] = 0;
        let c = &mut w.cities[1];
        c.city_id = 1;
        c.owner = 1;
        c.size = 1;
        c.gross_food = 2;
        c.specialists = 2;
        c.worked = (1 << 20) | (1 << 26);
        c.building = -1;
        c.buildings = [1 << 4, 0, 0, 0, 0];
        c.flags = 0;
        for expected in [2, 4] {
            let report = w.run_turn(&rules, None);
            assert_eq!(w.treasury[1], expected);
            assert_eq!(report.city_accounts.len(), 1);
            assert_eq!(
                (
                    report.city_accounts[0].1.income,
                    report.city_accounts[0].1.maintenance
                ),
                (3, 1)
            );
        }
    }
}
