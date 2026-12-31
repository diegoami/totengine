//! The order of a round in a game with scripts, and with [`CITIES_FIRST`] in every other: each civ's cities are worked at
//! the start of its own turn, as in the original (`0x4725c8`: the treasury, the upkeep, the cities one after the other), and
//! not all at the round's end as in games that began without it. ToTPP asks onTribeTurnBegin at `0x4725d8`, onCityProcessingComplete at `0x47273e` and
//! onTribeTurnEnd at `0x474cdd` (*static*), and a script gives and takes between them.

use super::Hook;
use crate::city_phase::FoodRouteState;
use crate::player::Game;
use crate::turn::TurnSummary;
use crate::WorldState;
use tot_kit::Rules;

/// The correction ([`WorldState::corrections`]) by which each civ's cities are worked as its turn begins, the player's in a
/// scenario's first round too: after the events of the turn it begins on, before the first orders. The civs before the player
/// have no turn in that round and no work done, and nothing follows the last orders before a deadline (*static*:
/// `0x47433c`, `0x4725c8`; the first screen of The Fall of Rome agrees). A turn that goes on from a save has had its work.
pub(crate) const CITIES_FIRST: u64 = 1 << 40;

/// Where such a game stands in its round.
#[derive(Debug, Clone, Default)]
pub(crate) struct Round {
    /// Whose turn has begun and not ended.
    running: Option<u8>,
    /// The turn the scripts were started on. Without [`CITIES_FIRST`] it works no city (*policy*).
    pub(super) opening: i16,
    food_routes: FoodRouteState,
    /// What the pass of the civ whose turn it is has brought, for the person's notices.
    done: Option<TurnSummary>,
}

impl Round {
    /// The cities of the civ whose turn it is have been worked, and nobody has asked what came of it.
    pub(crate) fn has_worked(&self) -> bool {
        self.done.is_some()
    }
}

impl WorldState {
    /// Whether each civ's cities are worked as its turn begins, and not at the round's end.
    pub(crate) fn works_cities_first(&self) -> bool {
        self.has_scripts() || self.corrections & CITIES_FIRST != 0
    }

    /// Whether what a city builds or buys now is still finished: in the last turn before a scenario's deadline no city is
    /// worked any more, where the cities are worked first.
    pub(crate) fn cities_work_again(&self) -> bool {
        let last = |limit: i16| i32::from(self.turn) + 1 >= i32::from(limit);
        !(self.works_cities_first() && self.scenario_limit().is_some_and(last))
    }

    /// The cities of one civ, as its turn begins.
    fn civ_city_turn(&mut self, rules: &Rules, civ: u8) -> TurnSummary {
        let mut sum = TurnSummary::default();
        let mut food_routes = self.scripts.round.food_routes;
        self.begin_production_round(civ);
        let wounds: Vec<_> = self.units.iter().map(|u| (u.id, u.damage)).collect();
        self.civ_city_phases(rules, civ, &mut food_routes, &mut sum, true);
        self.moves_of_the_healed(rules, civ, &wounds);
        self.finish_civ_pass(rules, civ);
        self.scripts.round.food_routes = food_routes;
        sum
    }
}

impl WorldState {
    /// The original keeps what a unit has spent (byte +10, zeroed as the year changes, `0x4702fc`) and reckons the rest from
    /// its wounds as they are; ours keeps the rest. So who heals as the turn begins (`0x472732`) gets the moves of the state
    /// it is in now. Only with [`CITIES_FIRST`]: in the older order all heal before they get their moves.
    fn moves_of_the_healed(&mut self, rules: &Rules, civ: u8, wounds: &[(u32, u8)]) {
        if self.corrections & CITIES_FIRST == 0 {
            return;
        }
        for (i, &(id, before)) in wounds.iter().enumerate() {
            let u = &self.units[i];
            if u.id != id || id == 0 || u.owner != civ || u.damage == before {
                continue;
            }
            let of = |damage| self.movement_allowance(rules, u.type_id.into(), civ, damage);
            let spent = of(before).saturating_sub(u.moves_left);
            self.units[i].moves_left = of(u.damage).saturating_sub(spent);
        }
    }
}

impl Game {
    /// The first turn of the person's civ, which began with the session, before the game could ask for [`CITIES_FIRST`]. Its
    /// cities are worked once the opening events have run; true when that has happened.
    pub(crate) fn work_the_first_turn(&mut self, civ: u8) -> bool {
        let asked = self.world.corrections & CITIES_FIRST != 0 && !self.resumed;
        let waits = self.may_run_opening_events() || !self.world.turn_has_begun(civ);
        if !asked || waits {
            return false;
        }
        self.begin_scripted_turn(civ);
        true
    }

    /// The start of `civ`'s turn in such a game, before its units have their orders. In others its units have their attacks anew, and no more.
    pub(crate) fn begin_scripted_turn(&mut self, civ: u8) {
        self.world.attacks_anew(civ);
        if !self.world.works_cities_first() {
            return;
        }
        self.end_scripted_turn();
        self.world.turn_of_scripts(civ);
        self.world.scripts.active = None;
        let turn = i32::from(self.world.turn);
        self.world.scripts.round.running = Some(civ);
        self.tell_scripts(Hook::TribeTurnBegin { turn, civ });
        let first = self.world.corrections & CITIES_FIRST == 0
            && self.world.turn == self.world.scripts.round.opening;
        if !first && self.world.game_over.is_none() {
            let sum = self.world.civ_city_turn(&self.rules, civ);
            self.world.scripts.round.done = Some(sum);
            self.settle_city_news();
        }
        self.tell_scripts(Hook::CitiesDone { turn, civ });
    }

    /// The end of the turn that is running.
    pub(crate) fn end_scripted_turn(&mut self) {
        if let Some(civ) = self.world.scripts.round.running.take() {
            let turn = i32::from(self.world.turn);
            self.tell_scripts(Hook::TribeTurnEnd { turn, civ });
        }
    }

    /// What the city pass at the start of the turn that is running has brought; once.
    pub(crate) fn scripted_city_turn(&mut self) -> TurnSummary {
        self.world.scripts.round.done.take().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests;
