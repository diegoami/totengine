//! What a client needs to show a battle: who fought, who was hit in each round, and what fell. A note beside the game,
//! kept only where a session asks for it ([`crate::human::HumanSession::tell_fights`]). It is no part of a checkpoint or
//! a checksum, draws nothing and changes nothing; programs that play a seat never ask.
use crate::combat::Battle;
use crate::nuclear::Blast;
use crate::{Unit, WorldState};
use tot_kit::Rules;

/// A round: who was hit, and by how much.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Blow {
    /// The attacker hits the defender; else it is hit.
    pub attacker_hits: bool,
    pub damage: i32,
}

/// One of the two before the first round.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Side {
    /// Its place in the world's list; past its end for a defender that fell.
    pub slot: usize,
    pub id: u32,
    pub kind: u8,
    pub owner: u8,
    pub at: (u16, u16),
    /// The most it can have, and what is gone of them.
    pub hit_points: i32,
    pub damage: i32,
    /// It is still there afterwards. A missile is not, though it wins.
    pub stands: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fight {
    pub attacker: Side,
    /// `None` for a missile on a place without a unit.
    pub defender: Option<Side>,
    pub at: (u16, u16),
    pub blows: Vec<Blow>,
    /// Who won; `None` where both stand, or a nuclear missile did its work.
    pub attacker_won: Option<bool>,
    /// What the winner has left.
    pub left: i32,
    pub promoted: bool,
    /// Everybody that fell, the beaten one first: type and civ.
    pub fell: Vec<(u8, u8)>,
    /// The attacker stood where the person did not see it.
    pub hidden: bool,
    /// A nuclear missile; `Some(false)` was turned back.
    pub nuclear: Option<bool>,
}

/// The note of a world whose session asked for it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Notes {
    /// Who looks on.
    pub(crate) person: u8,
    pub(crate) hidden: bool,
    /// The rounds of the battle that is being fought.
    pub(crate) blows: Vec<Blow>,
    pub(crate) fights: Vec<Fight>,
}

/// Nobody asks for so many at a time; a world that nobody asks keeps no more.
const MOST: usize = 64;

impl WorldState {
    fn side(&self, rules: &Rules, slot: usize, unit: &Unit) -> Side {
        Side {
            slot,
            id: unit.id,
            kind: unit.type_id,
            owner: unit.owner,
            at: (unit.x, unit.y),
            hit_points: Self::hp_max(rules, unit),
            damage: unit.damage.into(),
            stands: self.units.get(slot).is_some_and(|u| u.id == unit.id),
        }
    }

    fn note_fight(&mut self, fight: Fight) {
        if let Some(notes) = &mut self.fight_notes {
            if notes.fights.len() == MOST {
                notes.fights.remove(0);
            }
            notes.fights.push(fight);
        }
    }

    /// A battle begins.
    pub(crate) fn note_attacker(&mut self, rules: &Rules, unit: usize) {
        let Some(person) = self.fight_notes.as_ref().map(|n| n.person) else {
            return;
        };
        let u = &self.units[unit];
        let seen = self.sees_now(rules, person, u.x, u.y) && !self.hides(rules, person, unit);
        let hidden = u.owner != person && !seen;
        if let Some(notes) = &mut self.fight_notes {
            notes.blows.clear();
            notes.hidden = hidden;
        }
    }

    pub(crate) fn note_battle(&mut self, rules: &Rules, attacker: usize, b: &Battle) {
        let Some(notes) = &mut self.fight_notes else {
            return;
        };
        let blows = std::mem::take(&mut notes.blows);
        let hidden = notes.hidden;
        // Its place, where it still stands.
        let there = self.units.iter().position(|u| u.id == b.defender.id);
        let defender = self.side(rules, there.unwrap_or(usize::MAX), &b.defender);
        let attacker = self.side(rules, attacker, &b.attacker);
        // A script can end a battle while both stand.
        let nobody = b.kill_events.is_empty();
        let won = b.outcome.attacker_won;
        let (winner, damage) = match won {
            true => (&attacker, b.outcome.attacker_damage),
            false => (&defender, b.outcome.defender_damage),
        };
        let left = (winner.hit_points - damage).max(0);
        // A veteran stays one, and a missile is gone.
        let old = if won {
            b.attacker.veteran
        } else {
            b.defender.veteran
        };
        let flags = rules.unit_flags(winner.kind.into()).unwrap_or(0);
        let spent = flags & crate::combat::FLAG_ONE_SHOT != 0;
        let mut fell: Vec<(u8, u8)> = Vec::new();
        if !nobody {
            let all = std::iter::once(&b.killed).chain(&b.also_killed);
            fell.extend(all.map(|u| (u.type_id, u.owner)));
            // Both, where a script killed the winner too; and a missile is spent.
            if won && !attacker.stands && left == 0 {
                fell.push((attacker.kind, attacker.owner));
            }
        }
        self.note_fight(Fight {
            at: (b.defender.x, b.defender.y),
            blows,
            attacker_won: (!nobody).then_some(won),
            left,
            promoted: !nobody && b.outcome.winner_promoted && !old && !spent,
            fell,
            nuclear: None,
            hidden,
            attacker,
            defender: Some(defender),
        });
    }

    pub(crate) fn note_strike(&mut self, mut attacker: Side, at: (u16, u16), blast: &Blast) {
        let worked = blast.intercepted_by.is_none() && !blast.refused;
        attacker.stands = false;
        let gone = |u: &Unit| u.id != attacker.id;
        let fell = blast.killed.iter().filter(|u| gone(u));
        self.note_fight(Fight {
            at,
            blows: Vec::new(),
            attacker_won: None,
            left: 0,
            promoted: false,
            fell: fell.map(|u| (u.type_id, u.owner)).collect(),
            nuclear: Some(worked),
            hidden: self.fight_notes.as_ref().is_some_and(|n| n.hidden),
            attacker,
            defender: None,
        });
    }

    /// The missile before it flies, if anybody wants to know.
    pub(crate) fn striker(&mut self, rules: &Rules, unit: usize) -> Option<Side> {
        self.fight_notes.as_ref()?;
        self.note_attacker(rules, unit);
        Some(self.side(rules, unit, &self.units[unit]))
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::campaign::AiPolicy;
    use crate::human::{Command, Decision, HumanSession, Request};
    use crate::newgame::NewGameConfig;

    /// Grassland; the person's units at (10, 10), the other's at (12, 10), and no city.
    pub(crate) fn session(seed: u64, own: &[u8], foes: &[u8]) -> HumanSession {
        let rules = tot_kit::parse_rules(
            &format!(
                "{}\n{}",
                include_str!("../tests/fixtures/campaign-rules.txt"),
                include_str!("../tests/fixtures/builtin-settings.txt")
            )
            .replace("Unit 5, nil, 0, 1., 0, 1a", "Unit 5, nil, 0, 1., 0, 2a"),
        );
        let config = NewGameConfig {
            civilizations: 4,
            gameplay_seed: seed as u32,
            ..Default::default()
        };
        let mut s =
            HumanSession::generated_with_policy(config, rules, 1, AiPolicy::BuiltIn1).unwrap();
        while let Some(Decision::Research { id, available, .. }) = s.view().decision {
            let v = s.view();
            let request = Request {
                civ: 1,
                revision: v.revision,
                id: s.next_request_id().unwrap(),
                command: Command::Research {
                    decision: id,
                    advance: available[0],
                },
            };
            s.submit(request).unwrap();
        }
        s.edit_world_for_tests(|w, rules| {
            w.map.terrain.fill(2);
            w.map.improvements.fill(0);
            w.cities.clear();
            let blank = w.units[0].clone();
            let sides = [(1, 10, own), (2, 12, foes)];
            let all = sides
                .iter()
                .flat_map(|&(owner, x, kinds)| kinds.iter().map(move |&kind| (owner, x, kind)));
            w.units = (all.enumerate())
                .map(|(k, (owner, x, kind))| Unit {
                    id: 500 + k as u32,
                    type_id: kind,
                    owner,
                    x,
                    y: 10,
                    veteran: false,
                    damage: 0,
                    moves_left: w.movement_allowance(rules, kind.into(), owner, 0),
                    ..blank.clone()
                })
                .collect();
            for civ in [1, 2] {
                w.diplomacy[civ][3 - civ] = 0x2001;
            }
        });
        s
    }

    fn attack(s: &mut HumanSession) {
        let v = s.view();
        let unit = v.units[0];
        let request = Request {
            civ: 1,
            revision: v.revision,
            id: s.next_request_id().unwrap(),
            command: Command::Move { unit, to: (12, 10) },
        };
        s.submit(request).unwrap();
    }

    /// The rounds add up to what the battle did, and looking on changes neither the world nor its lots nor a checkpoint.
    #[test]
    fn the_blows_are_those_of_the_battle_and_change_nothing() {
        let (mut won, mut lost, mut promoted) = (0, 0, 0);
        for seed in 1..40 {
            let (mut plain, mut told) =
                (session(seed, &[5], &[2, 3]), session(seed, &[5], &[2, 3]));
            told.tell_fights(true);
            attack(&mut plain);
            attack(&mut told);
            assert_eq!(plain.checkpoint("x"), told.checkpoint("x"));
            let state = |s: &mut HumanSession| {
                let w = &s.game_mut().world;
                (w.checksum(), w.combat_rng.state(), w.combat_rng.draws())
            };
            assert_eq!(state(&mut plain), state(&mut told));
            assert!(plain.take_fights().is_empty());
            let fights = told.take_fights();
            assert!(told.take_fights().is_empty());
            let [f] = &fights[..] else {
                panic!("{fights:?}")
            };
            let foe = f.defender.as_ref().unwrap();
            assert_eq!(
                (f.attacker.at, foe.at, f.at),
                ((10, 10), (12, 10), (12, 10))
            );
            let hurt = |by_attacker: bool| -> i32 {
                let of = f.blows.iter().filter(|b| b.attacker_hits == by_attacker);
                of.map(|b| b.damage).sum()
            };
            let last = f.blows.last().unwrap();
            assert_eq!(Some(last.attacker_hits), f.attacker_won);
            assert_eq!(
                (f.attacker_won, f.attacker_won),
                (Some(f.attacker.stands), Some(!foe.stands))
            );
            if f.attacker_won == Some(true) {
                won += 1;
                assert!(hurt(true) >= foe.hit_points - foe.damage);
                assert_eq!(f.left, f.attacker.hit_points - hurt(false));
                // The whole stack in the open, the beaten one first.
                assert_eq!(f.fell.len(), 2);
                assert_eq!(f.fell[0], (foe.kind, 2));
            } else {
                lost += 1;
                assert!(hurt(false) >= f.attacker.hit_points);
                assert_eq!(f.left, foe.hit_points - hurt(true));
                assert_eq!(f.fell, [(5, 1)]);
            }
            promoted += usize::from(f.promoted);
        }
        assert!(
            won > 5 && lost > 5 && promoted > 5,
            "{won} {lost} {promoted}"
        );
    }

    /// A veteran proves nothing new, and what was noted before a battle is not of it.
    #[test]
    fn a_battle_is_noted_by_itself() {
        let mut won = 0;
        for seed in 1..20 {
            let mut s = session(seed, &[5], &[2]);
            s.tell_fights(true);
            s.edit_world_for_tests(|w, _| {
                w.units[0].veteran = true;
                w.units[1].veteran = true;
                let notes = w.fight_notes.as_mut().unwrap();
                notes.blows.push(Blow {
                    attacker_hits: true,
                    damage: 99,
                });
            });
            attack(&mut s);
            let fights = s.take_fights();
            assert!(fights[0].blows.iter().all(|b| b.damage == 1));
            assert!(!fights[0].promoted);
            won += usize::from(fights[0].attacker_won == Some(true));
        }
        assert!(won > 0);
    }

    #[test]
    fn an_attacker_out_of_sight_is_noted_as_such() {
        let mut s = session(1, &[5], &[2, 3]);
        s.tell_fights(true);
        s.edit_world_for_tests(|w, rules| {
            (w.units[2].x, w.units[2].y) = (40, 20);
            let mut hidden = |unit| {
                w.note_attacker(rules, unit);
                w.fight_notes.as_ref().unwrap().hidden
            };
            assert_eq!([0, 1, 2].map(&mut hidden), [false, false, true]);
        });
    }
}
