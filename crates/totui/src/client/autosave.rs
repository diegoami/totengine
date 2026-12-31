//! "Autosave each turn" (`@GAMEOPTIONS`): the game as the person's turn begins, in files of its own
//! ([`storage::autosave`]). The original keeps two in turn, as `Ha_Auto.SAV` and `Ha_Auto2.SAV` in a scenario's folder show.

use super::*;

impl Client {
    pub(super) fn autosave(&mut self) {
        let Some(v) = self.view().filter(|v| v.phase == Phase::Human) else {
            return;
        };
        let turn = v.observation.turn;
        let last = self.saved_turn.replace(turn);
        // The turn in which a game is opened is there already, or has only begun.
        if last.is_none_or(|last| last == turn) || !self.options.autosave || self.watching() {
            return;
        }
        let Some(l) = &self.loaded else { return };
        if l.session.gave_up().is_some() || v.game_over.is_some() {
            return;
        }
        let named = l.resources.profile.as_str();
        let file = named.strip_prefix(crate::resources::SCENARIO_PROFILE);
        let file = file.and_then(|f| f.rsplit('/').next());
        let game = file.map_or("", |f| f.rsplit_once('.').map_or(f, |(stem, _)| stem));
        let text = l.session.checkpoint(&l.identity);
        let snapshot = l.scenario_snapshot.as_deref();
        match storage::autosave(&self.saves, game, &text, snapshot) {
            Ok(name) => self.remember_game(Some((&name, text.len()))),
            Err(why) => self.status = format!("This turn was not saved: {why}."),
        }
    }
}
