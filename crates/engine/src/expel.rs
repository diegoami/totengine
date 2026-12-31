//! A person sends a computer civ's envoy home (`0x54d7cd..0x54e20c`): a unit steps at a lone Diplomat or Spy near a city of the
//! person's, whose civ has a cease-fire or a peace with them. The original asks whether to send it home, to attack or to
//! leave it (`EXPEL`). In games that ask for [`TROOPS`](crate::native_ai::parley::troops::TROOPS).
//!
//! *Static* besides the way home, which is that of a computer's expulsion (`tools/civ_talks_step_check.py`).

use crate::movement::NEIGHBOURS;
use crate::rng::GameRng;
use crate::WorldState;
use tot_kit::Rules;

/// Word of a civ towards another: the treaty is about to end, it has ended; cease-fire and peace.
const ENDING: u32 = 0x20;
const ENDED: u32 = 0x40;
const TREATY: u32 = 6;

impl WorldState {
    /// The envoy at `to` that the person's `unit` may send home.
    pub fn envoy_to_expel(&self, rules: &Rules, unit: usize, to: (u16, u16)) -> Option<usize> {
        let u = self.units.get(unit).filter(|u| u.id != 0)?;
        let beside = NEIGHBOURS
            .iter()
            .any(|&(dx, dy)| self.offset_tile(u.x, u.y, dx, dy) == Some(to));
        if !self.speaks_of_troops() || !self.is_human(u.owner) || u.moves_left == 0 || !beside {
            return None;
        }
        self.lone_envoy_on_step(rules, unit, to)
            .filter(|&envoy| self.runs_native_production(self.units[envoy].owner))
    }

    /// The envoy goes to its civ's best city, and the civ takes offence: it likes the person less, and one that fears the
    /// person's ship ends its treaty (`0x54e13f`). The unit stays where it is and keeps its moves.
    pub(crate) fn expel(&mut self, rules: &Rules, unit: usize, to: (u16, u16)) -> bool {
        let Some(envoy) = self.envoy_to_expel(rules, unit, to) else {
            return false;
        };
        let (person, civ) = (self.units[unit].owner, self.units[envoy].owner);
        self.send_envoy_home(rules, person, envoy);
        let (p, c) = (usize::from(person), usize::from(civ));
        if self.fears_the_space_race(rules, civ) {
            let word = &mut self.diplomacy[c][p];
            if *word & ENDING != 0 {
                *word = *word & !(TREATY | ENDING) | ENDED;
            } else {
                *word |= ENDING;
            }
        } else if let Some(ai) = &mut self.native_ai {
            let offence = ai.rng.next_between(0, 0x7fff) & 3;
            self.attitude_change(c, p, offence);
        }
        true
    }
}
