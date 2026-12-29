//! What the ships of a game mean to the civs that play as the original (#97): the glue between [`crate::spaceship`] and the
//! original's choices ([`crate::original_production::space`], [`crate::ai_purchase`]). In force with
//! [`COMPUTERS_SHIPS`]; other bots build no ships.
//!
//! The civ decides about its launch when a part is added (`0x552c3e`), and at no other time.

use crate::original_production::space::{NextPart, Plan, Rival, Ships};
use crate::spaceship::{carried, COMPUTERS_SHIPS, ROWS};
use crate::WorldState;
use tot_kit::Rules;

/// `0x607640`: the race is over.
const OVER: u16 = 2;

impl WorldState {
    /// Whether the computers of this game know of ships at all.
    pub(crate) fn computers_have_ships(&self) -> bool {
        self.has_ships() && self.corrections & COMPUTERS_SHIPS != 0
    }

    /// Whether `civ` is a computer that builds ships.
    pub(crate) fn builds_ships(&self, civ: u8) -> bool {
        self.computers_have_ships() && self.runs_native_production(civ)
    }

    /// `0x55281f(civ, group)` for the world: the part to build if one of `group` is thought of.
    fn next_ship_part(&self, rules: &Rules, civ: u8, group: usize) -> NextPart {
        let ship = self.ship(civ);
        let person = self.is_human(civ);
        // `0x5519b3` settles the arrival first, for a ship on the ground as well.
        let arrival = self.ship_seen(rules, civ).arrival;
        let plan = Plan {
            ship: Rival {
                launched: self.ship_launched(civ),
                arrives: arrival,
            },
            parts: ship.parts.map(i32::from),
            carried: std::array::from_fn(|kind| carried(ship, kind, person)),
            knows: ROWS.map(|row| self.knows(rules, civ, rules.improvement_prereq_raw(row))),
            year: self.year.into(),
            arrival,
        };
        let persons: Vec<_> = (1..8)
            .filter(|&c| self.is_human(c))
            .map(|c| Rival {
                launched: self.ship_launched(c),
                arrives: self.ship(c).arrival.into(),
            })
            .collect();
        plan.next(group, &persons)
    }

    /// The group that a computer's finished part of `group` becomes; `None` if no part is of use.
    pub(crate) fn computers_next_part(
        &self,
        rules: &Rules,
        civ: u8,
        group: usize,
    ) -> Option<usize> {
        match self.next_ship_part(rules, civ, group) {
            NextPart::Group(group) => Some(group),
            NextPart::Launched | NextPart::Nothing => None,
        }
    }

    /// `0x553026..0x5530ba`: when a computer begins its ship, the people who have none are talked to anew: the turns of
    /// their last talks (`0x5f7382`) become 0.
    pub(crate) fn make_themselves_heard(&mut self) {
        for person in 1..8 {
            if self.is_human(person) && !self.ship_begun(person) {
                if let Some(ai) = &mut self.native_ai {
                    ai.plans[usize::from(person)].stamps[1..].fill(0);
                }
            }
        }
    }

    /// A computer's city has the shields for a part, and none is of use: it is to choose anew.
    pub(crate) fn useless_part_is_funded(&self, rules: &Rules, index: usize, rows: i32) -> bool {
        let city = &self.cities[index];
        let civ = (city.owner & 15) as u8;
        let group = ROWS
            .iter()
            .position(|&row| i32::from(city.building) == -(row as i32));
        self.builds_ships(civ)
            && group.is_some_and(|group| {
                rules
                    .improvement_cost(ROWS[group])
                    .is_some_and(|cost| i32::from(city.shield_box) >= cost as i32 * rows)
                    && self.computers_next_part(rules, civ, group).is_none()
            })
    }

    /// What the production chooser asks about the ships.
    pub(super) fn ships_for_the_choice(&self, rules: &Rules, civ: u8) -> Option<Ships> {
        if !self.computers_have_ships() {
            return None;
        }
        let over = self.research_settings.flags & OVER != 0;
        let persons = || (1..8).filter(|&c| self.is_human(c));
        Some(Ships {
            open: self.may_build_ship(civ),
            useful: !over && self.computers_next_part(rules, civ, 0).is_some(),
            person_has_the_frame: self.is_human(civ) && self.ship(civ).parts[0] >= 38,
            begun: persons().any(|c| self.ship_begun(c)),
            launched: !over && persons().any(|c| self.ship_launched(c)),
            worth: self.ship_worth(rules, civ),
            leading_worth: self.ship_worth(rules, self.research_settings.reference_civ),
        })
    }

    /// `0x4ca0d1..0x4ca13f`: from the third level on, a computer in fear of a person's ship learns twice as fast while it
    /// lacks the advance of any part.
    pub(crate) fn hurries_to_space(&self, rules: &Rules, civ: u8) -> bool {
        self.builds_ships(civ)
            && self.difficulty > 1
            && self.fears_a_ship(rules, civ)
            && ROWS
                .iter()
                .any(|&row| !self.knows(rules, civ, rules.improvement_prereq_raw(row)))
    }
}

#[cfg(test)]
mod tests {
    use super::COMPUTERS_SHIPS;
    use crate::campaign::Campaign;
    use crate::native_ai::civ_pass::CivPass;
    use crate::native_ai::relations::{Talks, Watcher, AGENDA, ALLIANCE, CONTACT, PEACE};
    use crate::native_ai::tests::{campaign, rules_text};
    use crate::production::Built;
    use crate::spaceship::{News, APOLLO, BEGUN, LAUNCHED, SPACESHIP};
    use crate::WorldState;

    const BOTH: u64 = SPACESHIP | COMPUTERS_SHIPS;

    /// The campaigns' rules, where the parts have prices and advances of their own.
    fn rules() -> tot_kit::Rules {
        let mut text = rules_text();
        for (row, part) in [(36, "8, 0, T10"), (37, "16, 0, T11"), (38, "32, 0, T10")] {
            text = text.replace(
                &format!("Building {row}, 3, 1, nil"),
                &format!("Building {row}, {part}"),
            );
        }
        tot_kit::parse_rules(&text)
    }

    /// A campaign whose Apollo Program stands and whose civs know everything.
    fn late(seed: u32, corrections: u64) -> Campaign {
        let mut c = campaign(seed, 260);
        let w = &mut c.game.world;
        assert!(w.year > 0, "{}", w.year);
        w.corrections |= corrections;
        let city = w.cities.iter().position(|c| c.city_id != 0).unwrap();
        w.wonders[APOLLO] = city as i16;
        w.techs = [[0xff; 32]; 8];
        c
    }

    /// A living computer's city of it, and the civ.
    fn city_of(w: &WorldState) -> (usize, u8) {
        let own = |c: &crate::City| c.city_id != 0 && w.builds_ships((c.owner & 15) as u8);
        let city = w.cities.iter().position(own).unwrap();
        (city, (w.cities[city].owner & 15) as u8)
    }

    #[test]
    fn computers_ships_are_built_and_arrive() {
        let mut c = late(1, BOTH);
        for _ in 0..150 {
            c.advance(1).unwrap();
            if !c.game.world.ship_news.is_empty() {
                break;
            }
        }
        let w = &mut c.game.world;
        let [News::Launched { civ, arrival }, ..] = w.ship_news[..] else {
            panic!("{:?}", w.ship_news)
        };
        let ship = *w.ship(civ);
        assert_eq!(ship.flags & (BEGUN | LAUNCHED), BEGUN | LAUNCHED);
        assert_eq!((ship.arrival, &ship.parts[3..]), (arrival, &[1, 1, 1][..]));
        // Nobody of the civ goes on with a part.
        let own = |c: &&crate::City| c.city_id != 0 && c.owner & 15 == u16::from(civ);
        let at_it = |c: &crate::City| (-38..=-36).contains(&c.building);
        assert!(!w.cities.iter().filter(own).any(at_it));
        assert!(w.ship_news.contains(&News::Arrived { civ }) || w.year < arrival);
    }

    /// With [`SPACESHIP`] alone the same game has none, as every game had before.
    #[test]
    fn computers_ships_need_their_correction() {
        let mut c = late(1, SPACESHIP);
        c.advance(130).unwrap();
        let w = &c.game.world;
        assert!((1..8).all(|civ| w.ship(civ).flags == 0 && !w.builds_ships(civ)));
        // Nor does a computer that another bot plays.
        let w = &mut c.game.world;
        w.corrections |= COMPUTERS_SHIPS;
        let civ = city_of(w).1;
        w.native_ai.as_mut().unwrap().civs &= !(1 << civ);
        assert!(!w.builds_ships(civ) && w.computers_have_ships());
        assert!(w.cities.iter().all(|c| !(-38..=-36).contains(&c.building)));
    }

    /// What a finished part becomes: the group that is of use then, if the shields cover its price.
    #[test]
    fn computers_ships_settle_a_part_when_it_is_finished() {
        let mut c = late(1, BOTH);
        let w = &mut c.game.world;
        let rules = rules();
        let (city, civ) = city_of(w);
        let rows = w.shield_rows(&rules, civ);
        let price = |row: usize| rules.improvement_cost(row).unwrap() as i32 * rows;
        assert!(price(36) < price(38));
        let finish = |w: &WorldState, parts: [i16; 6], stock: i32| {
            let mut w = w.clone();
            w.ai_state.ships[usize::from(civ)].parts = parts;
            w.cities[city].building = -36;
            w.cities[city].flags &= !1;
            w.cities[city].shield_box = stock as u16;
            let built = w.production_step(&rules, city);
            let useless = w.useless_part_is_funded(&rules, city, rows);
            let city = &w.cities[city];
            (built, city.building, city.shield_box, *w.ship(civ), useless)
        };
        // Fifteen structurals carry one module of the first kind.
        let (built, item, stock, ship, _) = finish(w, [15, 0, 0, 0, 0, 0], price(38));
        assert_eq!(built, Some(Built::Improvement(38)));
        assert_eq!((item, stock, ship.parts), (-38, 0, [15, 0, 0, 1, 0, 0]));
        // Shields for a structural only: the city goes on with the module.
        let (built, item, stock, ship, useless) = finish(w, [15, 0, 0, 0, 0, 0], price(36));
        assert_eq!((built, item, useless), (None, -38, false));
        assert!(i32::from(stock) >= price(36) && ship.parts[3] == 0);
        // A ship that needs nothing: the city is to choose anew, with its shields.
        let (built, item, stock, _, useless) = finish(w, [39, 8, 8, 1, 1, 1], price(38));
        assert_eq!((built, item, useless), (None, -36, true));
        assert!(i32::from(stock) >= price(38));
        assert!(!finish(w, [39, 8, 8, 1, 1, 1], 0).4);
    }

    /// The first part: the people without a ship are talked to anew. And what the fall of a capital asks.
    #[test]
    fn computers_ships_begin_with_talks() {
        let mut c = late(1, BOTH);
        let rules = rules();
        let w = &mut c.game.world;
        let (city, civ, person) = with_a_person(w);
        let p = usize::from(person);
        w.native_ai.as_mut().unwrap().plans[p].stamps = [9; 8];
        w.cities[city].building = -36;
        w.cities[city].shield_box = 60_000;
        let after = |w: &WorldState| {
            let mut w = w.clone();
            assert!(w.production_step(&rules, city).is_some());
            w.native_ai.unwrap().plans[p].stamps
        };
        assert_eq!(after(w), [9; 8]);
        w.ai_state.ships[p].flags = 0;
        assert_eq!(after(w), [9, 0, 0, 0, 0, 0, 0, 0]);
        w.ai_state.ships[usize::from(civ)].flags = BEGUN;
        assert_eq!(after(w), [9; 8]);

        w.ai_state.ships[p].flags = BEGUN | LAUNCHED;
        let asked = |w: &WorldState| {
            let ctx = w.capture_context(civ);
            (ctx.flag1, ctx.flag2)
        };
        assert_eq!(asked(w), (1 << civ | 1 << person, 1 << person));
        w.corrections &= !COMPUTERS_SHIPS;
        assert_eq!(asked(w), (0, 0));
    }

    /// The civ of a computer's city, and a person who is ahead in space.
    fn with_a_person(w: &mut WorldState) -> (usize, u8, u8) {
        let (city, civ) = city_of(w);
        let person = if civ == 7 { 6 } else { 7 };
        w.human_mask = 1 << person;
        w.difficulty = 4;
        w.ai_state.ships[usize::from(person)].flags = BEGUN;
        (city, civ, person)
    }

    #[test]
    fn computers_ships_make_them_hurry() {
        let mut c = late(1, BOTH);
        let rules = rules();
        let w = &mut c.game.world;
        let (_, civ, person) = with_a_person(w);
        assert!(w.fears_the_space_race(&rules, civ));
        // Nothing is left to learn.
        assert!(!w.hurries_to_space(&rules, civ));
        w.techs[usize::from(civ)] = [0; 32];
        let known = (36..=38).all(|row| w.knows(&rules, civ, rules.improvement_prereq_raw(row)));
        assert!(!known && w.hurries_to_space(&rules, civ));
        w.difficulty = 1;
        assert!(!w.hurries_to_space(&rules, civ));
        w.difficulty = 2;
        assert!(w.hurries_to_space(&rules, civ) && !w.hurries_to_space(&rules, person));
        // A ship of its own that is further on takes the fear away.
        w.ai_state.ships[usize::from(civ)].parts[0] = 1;
        assert!(!w.fears_the_space_race(&rules, civ) && !w.hurries_to_space(&rules, civ));
        w.corrections &= !COMPUTERS_SHIPS;
        assert!(w.fears_the_space_race(&rules, civ) && !w.hurries_to_space(&rules, civ));
    }

    /// The purchase of a part: by the race, and none in older games.
    #[test]
    fn computers_ships_cost_them_gold() {
        let mut c = late(1, BOTH);
        let rules = rules();
        let w = &mut c.game.world;
        let (city, civ, person) = with_a_person(w);
        w.cities[city].building = -36;
        w.cities[city].flags = 0;
        w.cities[city].shield_box = 1;
        w.treasury[usize::from(civ)] = 1900;
        w.techs[usize::from(person)] = [0; 32];
        let rows = 100;
        let paid = |w: &WorldState| {
            let mut w = w.clone();
            let totals = w.city_totals(&rules, city, false).unwrap();
            let bought = w.purchase_city(city, 0, usize::from(civ), &totals, 0);
            let bought = w.native_purchase(&rules, usize::from(civ), &bought, rows);
            bought.map(|p| i32::from(p.stock) - 1)
        };
        assert_eq!(paid(w), Some(1900 >> 7));
        w.techs[usize::from(person)] = [0xff; 32];
        assert_eq!(paid(w), Some(2 * (1900 >> 7)));
        w.ai_state.ships[usize::from(person)].flags = 0;
        w.techs[usize::from(person)] = [0; 32];
        assert_eq!(paid(w), Some(0));
        w.corrections &= !COMPUTERS_SHIPS;
        assert_eq!(paid(w), None);
    }

    /// `0x4717a9`: on the two highest levels a civ with its ship under way likes the free governments half as much.
    #[test]
    fn computers_ships_make_them_warlike() {
        let mut c = late(1, BOTH);
        let rules = rules();
        let w = &mut c.game.world;
        let (_, civ, person) = with_a_person(w);
        // Far behind the leading person, which leaves the liking as it is.
        w.techs = [[0; 32]; 8];
        w.research_settings.reference_civ = person;
        w.ai_state.power_ranks = std::array::from_fn(|c| u8::from(c == usize::from(person)) * 7);
        w.research[usize::from(person)].acquired = 90;
        w.research[usize::from(civ)].acquired = 10;
        let liked = |w: &WorldState| {
            let mut pass = CivPass {
                liked: [0, 0, 0, 0, 0, 4000, 6000],
                moods: 0,
            };
            w.weigh_freedom(&rules, civ, 0, &mut pass);
            (pass.liked[5], pass.liked[6])
        };
        let before = liked(w);
        assert!(before.0 > 0 && before.1 > 0, "{before:?}");
        w.ai_state.ships[usize::from(civ)].flags = BEGUN;
        assert_eq!(liked(w), before);
        w.ai_state.ships[usize::from(civ)].flags = BEGUN | LAUNCHED;
        assert_eq!(liked(w), (before.0 / 2, before.1 / 2));
        w.difficulty = 3;
        let (republic, _) = liked(w);
        w.ai_state.ships[usize::from(civ)].flags = BEGUN;
        assert_eq!(liked(w).0, republic);
        w.difficulty = 4;
        w.ai_state.ships[usize::from(civ)].flags = BEGUN | LAUNCHED;
        w.corrections &= !COMPUTERS_SHIPS;
        assert_eq!(liked(w), before);
    }

    /// `0x5281d7`: two that ally against a person do not call on one whose ship is under way.
    #[test]
    fn computers_ships_spare_a_person_the_talk() {
        let mut c = late(1, BOTH);
        let rules = rules();
        let w = &mut c.game.world;
        w.human_mask = 1 << 7;
        w.difficulty = 4;
        w.diplomacy = [[0; 8]; 8];
        for (a, b) in [(1, 2), (2, 1)] {
            w.diplomacy[a][b] = CONTACT | PEACE;
        }
        // The person is the strongest, both at odds with them and heard of by them.
        w.ai_state.power_ranks = [0, 1, 2, 3, 4, 5, 6, 7];
        for a in [1, 2] {
            w.ai_state.attitudes[a][7] = 100;
            w.diplomacy[7][a] = CONTACT;
            w.diplomacy[a][7] = CONTACT;
        }
        let called = |w: &WorldState| {
            let mut w = w.clone();
            let mut talks = Talks {
                watcher: Watcher {
                    viewer: 7,
                    player: 7,
                    revealed: false,
                },
                rand: &mut || 1,
                persons: Vec::new(),
                live: false,
            };
            w.ally_or_part(&rules, 1, 2, &mut talks);
            assert!(w.diplomacy[1][2] & ALLIANCE != 0);
            w.diplomacy[1][7] & AGENDA != 0
        };
        assert!(called(w));
        w.ai_state.ships[7].flags = BEGUN | LAUNCHED;
        assert!(!called(w));
        w.corrections &= !COMPUTERS_SHIPS;
        assert!(called(w));
    }
}
