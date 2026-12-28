//! The order of a round in a game with scripts: each civ's cities are worked at the start of its own turn, as in the original
//! (`0x4725c8`: the treasury, the upkeep, the cities one after the other), and not all at the round's end as in every
//! other game here. ToTPP asks onTribeTurnBegin at `0x4725d8`, onCityProcessingComplete at `0x47273e` and
//! onTribeTurnEnd at `0x474cdd` (*static*), and a script gives and takes between them.

use super::Hook;
use crate::city_phase::FoodRouteState;
use crate::player::Game;
use crate::turn::TurnSummary;
use crate::WorldState;
use tot_kit::Rules;

/// Where a game with scripts stands in its round.
#[derive(Debug, Clone, Default)]
pub(crate) struct Round {
    /// Whose turn has begun and not ended.
    running: Option<u8>,
    /// The turn the scripts were started on. Its civs' cities were worked before the scenario began (*policy*: as in games
    /// without scripts, the first round works no city).
    pub(super) opening: i16,
    food_routes: FoodRouteState,
    /// What the pass of the civ whose turn it is has brought, for the person's notices.
    done: Option<TurnSummary>,
}

impl WorldState {
    /// The cities of one civ, as its turn begins.
    fn civ_city_turn(&mut self, rules: &Rules, civ: u8) -> TurnSummary {
        let mut sum = TurnSummary::default();
        let mut food_routes = self.scripts.round.food_routes;
        self.begin_production_round(civ);
        self.civ_city_phases(rules, civ, &mut food_routes, &mut sum, true);
        self.finish_civ_pass(rules, civ);
        self.scripts.round.food_routes = food_routes;
        sum
    }
}

impl Game {
    /// The start of `civ`'s turn in a game with scripts, before its units have their orders. In others its units have their attacks anew, and no more.
    pub(crate) fn begin_scripted_turn(&mut self, civ: u8) {
        self.world.attacks_anew(civ);
        if !self.world.has_scripts() {
            return;
        }
        self.end_scripted_turn();
        self.world.turn_of_scripts(civ);
        self.world.scripts.active = None;
        let turn = i32::from(self.world.turn);
        self.world.scripts.round.running = Some(civ);
        self.tell_scripts(Hook::TribeTurnBegin { turn, civ });
        if self.world.turn != self.world.scripts.round.opening && self.world.game_over.is_none() {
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
