//! Battles that a scenario's script takes a hand in: onInitiateCombat and onResolveCombat. The order of things is ToTPP's
//! (*static*, `TOTPP.dll`: the start `0x100136d7`, the script's turn `0x10013418`, the round `0x10011d03`, the end
//! `0x10011f7b` and `0x1001203d`), which puts them into the original's battle at `0x543b06` to `0x544985`.

use super::{Answer, Hook};
use crate::combat::Outcome;
use crate::WorldState;
use tot_kit::Rules;

/// The die each side throws and the damage it does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Dice {
    pub attacker: i32,
    pub attacker_power: i32,
    pub defender: i32,
    pub defender_power: i32,
}

/// What a script says of the next round.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Round {
    /// There is none: the battle is over, whoever stands.
    Over,
    /// The script has fought it itself.
    Own,
    /// The game fights it with these.
    Fight(Dice),
}

/// How a round went that the game has fought.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rolled {
    pub attacker_won: bool,
    pub attacker: i32,
    pub defender: i32,
    pub reroll: bool,
}

/// The end of such a battle. Both can be dead, and neither where the script ended it.
pub(crate) struct Fought {
    pub outcome: Outcome,
    pub attacker_dead: bool,
    pub defender_dead: bool,
}

/// A script that never ends its battle has it ended after so many rounds (*policy*).
const ENDLESS: u32 = 10_000;

impl WorldState {
    /// Fights the battle with the scenario's script, or gives `None` if it has none for battles.
    pub(crate) fn fight_by_script(
        &mut self,
        rules: &Rules,
        (attacker, defender): (usize, usize),
        dice: Dice,
        second_roll: bool,
        surprise: bool,
    ) -> Option<Fought> {
        let begun = self.tell_scripts(Hook::InitiateCombat {
            attacker,
            defender,
            dice,
            surprise,
        });
        let taken = begun == Answer::Yes(true);
        let older = Hook::ResolveCombat { attacker, defender };
        let mut goes_on = Answer::None;
        if !taken {
            goes_on = self.tell_scripts(older);
            if goes_on == Answer::None {
                return None;
            }
        }
        let armed = dice.attacker_power != 0 || dice.defender_power != 0;
        let (mut dice, first) = (dice, dice);
        let (mut rounds, mut last) = (0, None);
        // `0x5439a2`: when neither side can hurt the other there is no round.
        while (taken || armed) && rounds < ENDLESS {
            if taken {
                match self.tell_scripts(Hook::Round(last.take())) {
                    Answer::Round(Round::Own) => {
                        rounds += 1;
                        continue;
                    }
                    Answer::Round(Round::Fight(own)) => dice = own,
                    _ => break,
                }
            } else {
                if goes_on != Answer::Yes(true) {
                    break;
                }
                dice = first;
            }
            let rolled = self.roll_round(dice, second_roll);
            let (hit, power) = match rolled.attacker_won {
                true => (defender, dice.attacker_power),
                false => (attacker, dice.defender_power),
            };
            let damage = &mut self.units[hit].damage;
            *damage = (i32::from(*damage) + power).clamp(0, 255) as u8;
            if let Some(notes) = &mut self.fight_notes {
                notes.blows.push(crate::fights::Blow {
                    attacker_hits: rolled.attacker_won,
                    damage: power,
                });
            }
            last = Some(rolled);
            rounds += 1;
            if !taken {
                goes_on = self.tell_scripts(older);
            }
        }
        let dead =
            |w: &Self, i: usize| Self::hp_max(rules, &w.units[i]) <= w.units[i].damage.into();
        let (attacker_dead, defender_dead) = (dead(self, attacker), dead(self, defender));
        // One draw where one of the two is left, with the dice of the last round (`0x10012f31`).
        let mut promoted = false;
        if attacker_dead != defender_dead {
            let (own, other, winner) = match defender_dead {
                true => (dice.attacker, dice.defender, attacker),
                false => (dice.defender, dice.attacker, defender),
            };
            let roll = self.combat_rng.roll(own + other);
            promoted = roll <= other || self.has_active_wonder(rules, self.units[winner].owner, 7);
        }
        Some(Fought {
            outcome: Outcome {
                attacker_damage: self.units[attacker].damage.into(),
                defender_damage: self.units[defender].damage.into(),
                attacker_won: defender_dead && !attacker_dead,
                rounds,
                winner_promoted: promoted,
            },
            attacker_dead,
            defender_dead,
        })
    }

    /// One round. The second throw counts by itself, also where it is even: ToTPP's own differs there from the original's.
    fn roll_round(&mut self, dice: Dice, second_roll: bool) -> Rolled {
        let mut throw = || {
            let attacker = self.combat_rng.roll(dice.attacker);
            (attacker, self.combat_rng.roll(dice.defender))
        };
        let (mut a, mut d) = throw();
        let reroll = second_roll && a > d;
        if reroll {
            (a, d) = throw();
        }
        Rolled {
            attacker_won: a > d,
            attacker: a,
            defender: d,
            reroll,
        }
    }
}
