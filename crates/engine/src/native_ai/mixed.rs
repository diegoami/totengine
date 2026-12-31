//! A game in which the original's AI plays some computer civs and another policy the others.
//!
//! `original-units-1` was written for games whose computer civs are all its own, and the original knows
//! no other kind: to it a civ is a computer's or a person's. **Engine policy** for one that is neither
//! ([`super::NativeAi::others`]): it is a computer civ whose **units, cities, research, rates and
//! government are its policy's**, and for the rest the original's rules hold for it as for all:
//!
//! * **Its tables.** The original's AI reads its rivals' strength per landmass, attack and defence, kinds
//!   of units and wonders under way where its own strategy pass has left them. Such a civ has no pass of its
//!   own, so its tables are worked out once a turn on a copy of the world, as a person's are.
//! * **Its treaties.** Two civs that meet settle war, peace or alliance by the original's rules,
//!   whoever plays them. The marks and treaties of such a civ grow older once a turn like
//!   those of the others; else a grudge of its would never be forgotten, nor a contact.
//! * **Its attacks.** `builtin-1` knows no treaties and attacks whom it can. The battle then ends the
//!   treaty and there is war, by the same rule (`0x541ef8`, `0x53ac50`) as for the original's own; else the
//!   other civ would go on keeping a peace nobody else keeps. A capture ends treaties for everybody already.
//! * **Its talks with a person.** It sends no emissary, brings no demand and calls for no help, as in a game that its
//!   policy plays alone; a person can offer it peace in a war. All it does to a person is told like the others' deeds.
//! * **A new tribe** in its place begins with empty tables and without the old one's grudges.
//!
//! Both happen before the first of the original's own civs in a turn, where a person's tables are worked
//! out. A game of one policy has no such civ, and nothing here runs in it.

use super::NativeAi;
use crate::WorldState;
use tot_kit::Rules;

impl WorldState {
    /// These computer civs, a bit each, are another policy's. Asked for before the game begins.
    pub(crate) fn others_play(&mut self, civs: u8) {
        let seed = self.rng_seed as u32;
        self.native_ai
            .get_or_insert_with(|| Box::new(NativeAi::new(seed)));
        self.first_attitudes();
        if let Some(ai) = &mut self.native_ai {
            ai.others = civs;
            ai.civs &= !civs;
        }
    }

    pub(super) fn is_anothers(&self, civ: u8) -> bool {
        civ < 8 && (self.native_ai.as_ref()).is_some_and(|ai| ai.others >> civ & 1 != 0)
    }

    /// Before the turn's first strategy pass: what a turn of its own does to such a civ's treaties. Its tables
    /// follow in [`WorldState::strategy_pass`].
    pub(super) fn others_turn(&mut self, rules: &Rules) {
        let Some(ai) = &self.native_ai else { return };
        let others = ai.others;
        if others == 0 || ai.watched == self.turn {
            return;
        }
        for civ in (1..8u8).filter(|c| others >> c & 1 != 0) {
            if !self.civ_alive(civ) {
                continue;
            }
            let mark = self.tribe_mark(civ);
            if let Some(ai) = &mut self.native_ai {
                let c = usize::from(civ);
                // The turn stays that of nobody: `own_counts` asks for it.
                let held_by = std::mem::replace(&mut ai.tribes[c], (mark, i16::MIN)).0;
                if held_by != mark && held_by != 0 {
                    ai.forget(civ);
                }
            }
            self.relations_step(rules, civ);
        }
    }

    /// The battle such a civ's unit is about to give on the tile `to`.
    pub(crate) fn others_attack(&mut self, rules: &Rules, unit: usize, to: (u16, u16)) {
        let civ = self.units[unit].owner;
        if !self.is_anothers(civ) {
            return;
        }
        let there = |o: &&crate::Unit| o.id != 0 && (o.x, o.y) == to && o.owner != civ;
        if let Some(rival) = self.units.iter().find(there).map(|o| o.owner) {
            self.fight_ends_treaties(rules, unit, rival, to);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::relations::{ALLIANCE, CONTACT, MET, PEACE, REVENGE, WAR};
    use super::super::tests::{config, rules};
    use crate::campaign::AiPolicy::{BuiltIn1, OriginalUnits1};
    use crate::lineup::LineUp;
    use crate::player::{Game, Order, OrderResult};
    use crate::WorldState;

    const TREATIES: u32 = PEACE | ALLIANCE;

    /// The generated game of `seed` with `lineup`'s players.
    fn game(seed: u32, lineup: LineUp) -> Game {
        let config = config(seed);
        let mut game = Game::generated(config, rules()).unwrap();
        if lineup.others() != 0 {
            game.world.others_play(lineup.others());
        }
        for civ in config.slots(&game.rules).unwrap() {
            let player = lineup.of(civ).player(&game.rules, u64::from(seed), civ);
            game.players[usize::from(civ)] = Some(player.unwrap());
        }
        game
    }

    fn word(w: &WorldState, a: u8, b: u8) -> u32 {
        w.diplomacy[usize::from(a)][usize::from(b)]
    }

    /// Whole games with one other civ, and with one of the original's among others: each civ is its own
    /// policy's in everything, nothing unwritten is read, and the same start plays the same game.
    #[test]
    fn mixed_games_are_played_whole_and_again() {
        let odd = LineUp::from(OriginalUnits1).with(2, BuiltIn1);
        let lone = LineUp::from(BuiltIn1).with(3, OriginalUnits1);
        let games: Vec<_> = [(1, odd), (2, odd), (3, lone), (4, lone)]
            .into_iter()
            .map(|(seed, lineup)| {
                std::thread::spawn(move || {
                    let (mut a, mut b) = (game(seed, lineup), game(seed, lineup));
                    let mut relations = 0;
                    for _ in 0..90 {
                        a.play_turn();
                        b.play_turn();
                        let ai = a.world.native_ai.as_ref().unwrap();
                        assert_eq!(ai.civs & lineup.others(), 0, "seed {seed}");
                        relations = ai.tally.relations.first_contacts;
                    }
                    assert_eq!(a.world.checksum(), b.world.checksum(), "seed {seed}");
                    let t = a.world.native_ai.as_ref().unwrap().tally;
                    assert_eq!((t.missing, t.off_the_map), (0, 0), "seed {seed}: {t:?}");
                    assert!(t.visits > 50, "seed {seed}: {t:?}");
                    for line in a.log().lines().filter(|l| l.starts_with("T ")) {
                        let civ: u8 = line.split(' ').nth(3).unwrap().parse().unwrap();
                        let native = line.contains(" unit-ai ");
                        assert!(
                            !native || lineup.of(civ) == OriginalUnits1,
                            "seed {seed}: {line}"
                        );
                    }
                    relations
                })
            })
            .collect();
        let met: u64 = games.into_iter().map(|g| g.join().unwrap()).sum();
        assert!(met > 0, "somebody met somebody");
    }

    /// The tables of a civ of another policy are those its own pass would leave, each turn; where nobody said
    /// that it is another's, they stay empty.
    #[test]
    fn the_others_tables_are_kept() {
        let lineup = LineUp::from(OriginalUnits1).with(2, BuiltIn1);
        let play = |seed, told: bool| {
            let mut game = game(seed, lineup);
            if !told {
                game.world.others_play(0);
            }
            for _ in 0..40 {
                game.play_turn();
            }
            game.world
        };
        let mut largest = 0;
        for seed in 1..=6 {
            let w = play(seed, true);
            let units = w.units.iter().filter(|u| u.id != 0 && u.owner == 2).count() as u32;
            let tables = &w.native_ai.as_ref().unwrap().tables[2];
            let counted: u32 = tables.types.iter().map(|&n| u32::from(n)).sum();
            // As of the last turn's beginning: a few may have come or gone since.
            assert!(
                counted.abs_diff(units) <= 3,
                "seed {seed}: {counted} of {units}"
            );
            assert!(units == 0 || tables.strength.iter().any(|&s| s > 0));
            largest = largest.max(units);

            let w = play(seed, false);
            assert_eq!(w.native_ai.as_ref().unwrap().tables[2].attack_defence, 0);
        }
        assert!(largest >= 2, "{largest}");
    }

    /// The installed scenarios with every second seat another's, in turn: nothing unwritten is read, and the
    /// original's own civs know the strength of the others.
    #[test]
    fn installed_scenarios_are_played_mixed() {
        use super::super::tests::scenarios::installed;
        use crate::human::ScenarioStartMode::FreshTurn;
        let files = [
            "FallRome/ROMFALL.scn",
            "Scenario/Hannibal/Hannibal.scn",
            "Scenario/Roman Civil Wars/RomCivWars.SCN",
            "Scenario/ToT_Constantine/Const.scn",
        ];
        let play = |n: usize, path: &str| {
            let Some(s) = installed(path) else { return };
            let mut lineup = LineUp::from(OriginalUnits1);
            for civ in (1 + n as u8 % 2..8).step_by(2) {
                lineup = lineup.with(civ, BuiltIn1);
            }
            let (rules, events) = (s.rules.clone(), s.events.clone());
            let game = Game::scenario_human(path, &s.bytes, 7, rules, events, 1, true, FreshTurn);
            let mut game = game.unwrap().0;
            game.world.human_mask = 0;
            game.take_over_plans(&s.bytes, false).unwrap();
            game.world.others_play(lineup.others());
            for civ in 1..8 {
                let player = lineup.of(civ).player(&game.rules, 7, civ).unwrap();
                game.players[usize::from(civ)] = Some(player);
            }
            for _ in 0..3 {
                game.play_turn();
            }
            let w = &game.world;
            let ai = w.native_ai.as_ref().unwrap();
            assert_eq!((ai.tally.missing, ai.tally.off_the_map), (0, 0), "{path}");
            assert_eq!(ai.civs & ai.others, 0, "{path}");
            for civ in (1..8u8).filter(|&c| ai.others >> c & 1 != 0 && w.civ_alive(c)) {
                let units = w.units.iter().filter(|u| u.id != 0 && u.owner == civ);
                let units = units.count() as i32;
                let types = ai.tables[usize::from(civ)].types.iter();
                let counted = types.map(|&n| i32::from(n)).sum::<i32>();
                // Since the last turn's beginning some have come and gone.
                assert!(
                    (counted - units).abs() <= 6 + units / 5,
                    "{path} {civ}: {counted}, {units}"
                );
            }
        };
        std::thread::scope(|scope| {
            for (n, path) in files.into_iter().enumerate() {
                scope.spawn(move || play(n, path));
            }
        });
    }

    /// A battle begun by a civ that knows no treaties ends them, and there is war; in a game of `builtin-1` alone
    /// they stay, as they always have.
    #[test]
    fn an_attack_of_anothers_civ_ends_the_peace() {
        for (mixed, bits) in [(true, PEACE), (true, PEACE | ALLIANCE), (false, PEACE)] {
            let lineup = LineUp::from(BuiltIn1).with(3, OriginalUnits1);
            let mut game = game(3, lineup);
            if !mixed {
                game.world.native_ai = None;
            }
            let rules = game.rules.clone();
            let w = &mut game.world;
            for word in [(2, 3), (3, 2)] {
                w.diplomacy[word.0][word.1] = CONTACT | bits;
            }
            let slot = |civ: u8| (w.units.iter()).position(|u| u.id != 0 && u.owner == civ);
            let (a, d) = (slot(2).unwrap(), slot(3).unwrap());
            let at = (w.units[a].x, w.units[a].y);
            // An attacker and, beside it in the open, a stranger.
            let to = crate::movement::NEIGHBOURS
                .iter()
                .filter_map(|&(dx, dy)| w.offset_tile(at.0, at.1, dx, dy))
                .find(|&(x, y)| {
                    let land = w.map.terrain[w.map.stored_index(x, y).unwrap()] != 10;
                    land && w.city_at(x, y).is_none()
                        && !w.units.iter().any(|u| u.id != 0 && (u.x, u.y) == (x, y))
                })
                .expect("land beside it");
            let strongest = (0..rules.unit_names().len())
                .filter(|&t| rules.unit_domain(t) == Some(0))
                .max_by_key(|&t| rules.unit_attack(t).unwrap_or(0))
                .unwrap();
            w.units[a].type_id = strongest as u8;
            w.units[a].moves_left = 3;
            (w.units[d].x, w.units[d].y) = to;
            let result = w.apply_order(&rules, None, 2, Order::Move { unit: a, to });
            assert!(matches!(result, OrderResult::Attacked { .. }), "{result:?}");
            let now = [word(w, 2, 3), word(w, 3, 2)];
            if mixed {
                assert!(now.iter().all(|n| n & WAR != 0 && n & TREATIES == 0));
                let broken = w.native_ai.as_ref().unwrap().tally.relations.broken;
                assert_eq!(broken, 1);
            } else {
                assert_eq!(now, [CONTACT | bits; 2]);
            }
        }
    }

    /// Its grudges and contacts are forgotten in time, once a turn at most, and a new tribe in its place has
    /// none of the old one's.
    #[test]
    fn the_others_treaties_grow_older() {
        let rules = rules();
        let mut w = game(3, LineUp::from(BuiltIn1).with(3, OriginalUnits1)).world;
        w.turn = 32;
        w.diplomacy[2][4] = CONTACT | MET | WAR | REVENGE;
        w.diplomacy[4][2] = CONTACT | WAR;
        w.others_turn(&rules);
        assert_eq!(word(&w, 2, 4) & (REVENGE | MET), 0);
        // It had no pass of its own: the round's close goes on counting its cities.
        assert!(w.own_counts().is_empty());
        // The pass that follows closes the turn; asked again in it, nothing happens.
        let ai = w.native_ai.as_mut().unwrap();
        ai.watched = 32;
        (ai.plans[2].pair[3], ai.plans[3].pair[2]) = (5, 6);
        w.diplomacy[2][4] = REVENGE;
        w.others_turn(&rules);
        assert_eq!(word(&w, 2, 4), REVENGE);

        w.turn = 33;
        w.others_turn(&rules);
        let pairs = |w: &WorldState| {
            let ai = w.native_ai.as_ref().unwrap();
            (ai.plans[2].pair[3], ai.plans[3].pair[2])
        };
        assert_eq!(pairs(&w), (5, 6));
        w.ai_state.leader_ids[2] += 1;
        w.others_turn(&rules);
        assert_eq!(pairs(&w), (0, 0));
    }
}
