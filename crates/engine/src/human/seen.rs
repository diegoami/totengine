//! What a person's civ saw while the others moved, for every policy: fights, and cities that changed hands. A
//! [`Dispatch`] says what the original tells; this says what was there to see, with both units and the winner.
//!
//! It is read from the world before and after a move, as a watched game's sights are. It reaches no rule and no random
//! number, is not in a checkpoint and is made again when one is replayed.

use super::watch::Before;
use super::*;

/// One thing seen in the others' moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub turn: i16,
    /// So many of the session's dispatches ([`HumanView::dispatch_serial`]) came before it.
    pub after: u64,
    pub sight: Sight,
}

/// Since the person's last turn ended, oldest first, and how many in this session.
#[derive(Clone, Default)]
pub(super) struct Sights {
    pub(super) list: Vec<Seen>,
    pub(super) serial: u64,
}

impl HumanSession {
    /// Runs a move of `civ`'s and keeps what the person's civ saw of it.
    pub(super) fn seeing<T>(&mut self, civ: u8, moves: impl FnOnce(&mut Self) -> T) -> T {
        if self.watch.is_some() {
            return moves(self);
        }
        let near =
            |s: &Self, at: (u16, u16)| s.game.world.sees_now(&s.game.rules, s.human, at.0, at.1);
        let before = Before::new(&self.game.world);
        let (turn, after) = (self.game.world.turn, self.foreign.serial);
        let result = moves(self);
        let fought = self.new_fights();
        for fight in fought {
            if self.concerns_the_person(&fight) || near(self, fight.at) {
                self.fights.push(fight);
            }
        }
        let world = &self.game.world;
        let battle = before.battle(world, &self.game.rules, civ);
        let told = self.reports_moves();
        let sights = battle.into_iter().chain(before.compare(world, Some(civ)));
        let new: Vec<Seen> = sights
            .filter(|s| match s {
                Sight::Battle { .. } | Sight::City { from: Some(_), .. } => true,
                // The original's own words for it are a dispatch.
                Sight::Pact { .. } => !told,
                _ => false,
            })
            .filter(|s| self.watcher_sees(s))
            .map(|sight| Seen { turn, after, sight })
            .collect();
        self.sights.serial += new.len() as u64;
        self.sights.list.extend(new);
        result
    }
}

impl HumanSession {
    /// Whether battles are to be told ([`crate::fights`]), for a client that shows them.
    pub fn tell_fights(&mut self, tell: bool) {
        let notes = &mut self.game.world.fight_notes;
        if tell != notes.is_some() {
            *notes = tell.then(|| crate::fights::Notes {
                person: self.human,
                ..Default::default()
            });
            self.fights.clear();
        }
    }

    fn new_fights(&mut self) -> Vec<crate::fights::Fight> {
        let notes = self.game.world.fight_notes.as_mut();
        notes.map_or_else(Vec::new, |n| std::mem::take(&mut n.fights))
    }

    fn concerns_the_person(&self, f: &crate::fights::Fight) -> bool {
        let theirs = |s: &crate::fights::Side| s.owner == self.human;
        theirs(&f.attacker)
            || f.defender.as_ref().is_some_and(theirs)
            || f.fell.iter().any(|u| u.1 == self.human)
    }

    /// The battles since the last time, those that the person's civ fought or saw.
    pub fn take_fights(&mut self) -> Vec<crate::fights::Fight> {
        let own = self.new_fights().into_iter();
        let own: Vec<_> = own.filter(|f| self.concerns_the_person(f)).collect();
        self.fights.extend(own);
        std::mem::take(&mut self.fights)
    }

    /// Whether there is a battle to take.
    pub fn has_fights(&self) -> bool {
        !self.fights.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::campaign::AiPolicy;

    /// Grassland, a unit of the person's at (10, 10), and two others far away and out of sight at (40, 20).
    fn session() -> HumanSession {
        let rules = tot_kit::parse_rules(&format!(
            "{}\n{}",
            include_str!("../../tests/fixtures/campaign-rules.txt"),
            include_str!("../../tests/fixtures/builtin-settings.txt")
        ));
        let config = NewGameConfig {
            civilizations: 4,
            ..Default::default()
        };
        let mut s =
            HumanSession::generated_with_policy(config, rules, 1, AiPolicy::BuiltIn1).unwrap();
        let w = &mut s.game.world;
        w.map.terrain.fill(2);
        w.map.improvements.fill(0);
        let blank = w.units[0].clone();
        let units = [(1, 10, 10), (2, 12, 10), (2, 40, 20), (3, 42, 20)];
        w.units = (units.iter().enumerate())
            .map(|(k, &(owner, x, y))| crate::Unit {
                id: 500 + k as u32,
                type_id: 2,
                owner,
                x,
                y,
                ..blank.clone()
            })
            .collect();
        w.cities.clear();
        s
    }

    /// The unit in `slot` falls to its neighbour in a move of civ 2's.
    fn falls(s: &mut HumanSession, slot: usize, by: usize) -> Vec<Seen> {
        s.sights.list.clear();
        s.seeing(2, |s| {
            s.game.world.units[slot].id = 0;
            s.game.world.units[by].moves_left = 0;
        });
        s.sights.list.clone()
    }

    #[test]
    fn a_fight_out_of_sight_is_not_seen() {
        let mut s = session();
        for u in &mut s.game.world.units {
            u.moves_left = 3;
        }
        assert!(
            !s.game.world.sees_now(&s.game.rules, 1, 42, 20)
                && s.game.world.sees_now(&s.game.rules, 1, 12, 10)
        );
        assert_eq!(falls(&mut s, 3, 2), []);
        assert_eq!(s.sights.serial, 0);
        // The same fight beside a unit of the person's.
        let mut s = session();
        for u in &mut s.game.world.units {
            u.moves_left = 3;
        }
        for (slot, at) in [(2, (12, 12)), (3, (11, 11))] {
            let u = &mut s.game.world.units[slot];
            (u.x, u.y) = at;
        }
        s.game.world.units[1].moves_left = 0;
        let seen = falls(&mut s, 3, 2);
        assert!(
            matches!(
                seen[..],
                [Seen {
                    sight: Sight::Battle {
                        attacker: (2, 2),
                        defender: (3, 2),
                        won: true,
                        fell: 1,
                        ..
                    },
                    ..
                }]
            ),
            "{seen:?}"
        );
    }

    #[test]
    fn an_attack_on_the_persons_unit_is_seen_and_a_founding_is_not() {
        let mut s = session();
        for u in &mut s.game.world.units {
            u.moves_left = 3;
        }
        let turn = s.game.world.turn;
        s.foreign.serial = 4;
        let seen = falls(&mut s, 0, 1);
        assert_eq!((seen.len(), seen[0].turn, seen[0].after), (1, turn, 4));
        assert!(matches!(
            seen[0].sight,
            Sight::Battle {
                defender: (1, 2),
                ..
            }
        ));
        assert_eq!(s.sights.serial, 1);
        // The unit is there again, to see what is beside it.
        s.game.world.units[0].id = 500;
        s.sights.list.clear();
        let mut city = crate::boot(&crate::tests_support::synthetic_save(), 1).cities[0].clone();
        (city.owner, city.x, city.y, city.city_id) = (2, 11, 11, 77);
        assert!(s.game.world.sees_now(&s.game.rules, 1, 11, 11));
        s.seeing(2, |s| s.game.world.cities.push(city));
        assert_eq!(s.sights.list, [], "a founding beside the person's unit");
        s.seeing(3, |s| s.game.world.cities[0].owner = 3);
        let taken = s.sights.list.iter().map(|s| &s.sight).collect::<Vec<_>>();
        assert!(
            matches!(
                taken[..],
                [Sight::City {
                    from: Some(2),
                    to: Some(3),
                    ..
                }]
            ),
            "{taken:?}"
        );
    }
}
