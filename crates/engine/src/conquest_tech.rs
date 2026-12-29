//! The technology a conqueror takes with a city (`0x53b26b(captor, victim)`, called at `0x53e702`
//! of the capture dispatcher `0x53c765`). The pick itself is native-verified
//! ([`WorldState::steal_pick`], `tools/steal_pick_check.py`); the advance value it ranks by is the
//! research valuation `0x49c95d` ([`crate::ai_research::value`], verified by
//! `tools/ai_research_value_check.py`). **Engine composition, not probed as a whole:** the value's
//! inputs come from the world adapter [`ValueContext::from_world`], and a human captor takes the
//! row a computer would (the original opens the list `0x53b26b` shows).
//!
//! Skipped when `0x607640 & 0x80` and `0x5f5e50 & 0x20` (a scenario switch).

use crate::ai_research::{value, ValueContext, ValueRules};
use crate::steal::PickContext;
use crate::WorldState;
use tot_kit::Rules;

impl WorldState {
    /// The technology `captor` takes from `victim` with a captured city: the pick of
    /// `0x53b26b`, granted. Returns the advance, if any.
    pub fn conquest_technology(&mut self, rules: &Rules, captor: u8, victim: u8) -> Option<usize> {
        if captor == 0 || victim == 0 {
            return None;
        }
        if self.research_settings.flags & 0x80 != 0
            && self.ai_state.scenario_flags.unwrap_or(0) & 0x20 != 0
        {
            return None;
        }
        let tables = ValueRules::from_rules(rules).ok()?;
        let state = ValueContext::from_world(self, rules, captor).ok()?;
        let values: Vec<i32> = (0..self.advances(rules))
            .map(|t| value(&tables, &state, t).unwrap_or(1))
            .collect();
        let rows = self.steal_list(rules, captor, victim);
        // The row a computer takes (a later row wins a tie, values below -999 never count).
        let mut best: Option<(i32, usize)> = None;
        for (i, &t) in rows.iter().enumerate() {
            if values[t] >= best.map_or(-999, |b| b.0) {
                best = Some((values[t], i));
            }
        }
        let ctx = PickContext {
            active: captor,
            battle: false,
            net_mode: 0,
            pick: best?.1,
        };
        let pick = self.steal_pick(rules, captor, victim, &|t| values[t], &ctx)?;
        let advance = usize::try_from(pick.advance).ok()?;
        self.grant_advance_with_rules(rules, captor, advance);
        Some(advance)
    }
}
