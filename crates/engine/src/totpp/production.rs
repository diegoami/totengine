//! ToTPP's rows about production and trade.
//!
//! * **`NoIncrementalRushBuy`** other than 0: after a person has bought a city's production, it can be neither changed
//!   nor bought again until the city's next turn (`0x10003d6b`, the city's flag [`BOUGHT`]).
//! * **`ProductionCarryOver`**: whether what is left of the shields stays for the next item; one value for all, or three
//!   for units, improvements and wonders (`0x10016a15`). The original drops it for a person's improvements and for
//!   everybody's wonders.
//! * **`LWPreserveVeterancy`** other than 0: units that Leonardo's Workshop renews stay veterans (`0x10013e36`).
//! * **`TradeGoldMultiplier`**, **`TradeScienceMultiplier`**: the percentage of a caravan's revenue that is paid in gold, and
//!   in science (`0x1001dd57`), rounded towards zero.

use tot_kit::Rules;

use super::{Row, SCENARIO_PRODUCTION};
use crate::WorldState;

pub(super) const FOLLOWED: [Row; 5] = [
    ("NoIncrementalRushBuy", |v| v != 0),
    ("ProductionCarryOver", |v| v != 0),
    ("LWPreserveVeterancy", |v| v != 0),
    ("TradeGoldMultiplier", |v| v != 100),
    ("TradeScienceMultiplier", |v| v != 100),
];

/// The city's production was bought this turn: the bit the library takes for it (`0x40000000`), which the original
/// uses for nothing.
pub(crate) const BOUGHT: u32 = 0x4000_0000;
pub(crate) const LOCKED: &str = "its production was bought this turn and is settled";

/// What a city completes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Item {
    Unit,
    Improvement,
    Wonder,
}

impl WorldState {
    fn production_row(&self, rules: &Rules, name: &str) -> Option<i64> {
        self.row_of(SCENARIO_PRODUCTION, rules, name)
    }

    pub(crate) fn locks_what_is_bought(&self, rules: &Rules) -> bool {
        let asked = self.production_row(rules, "NoIncrementalRushBuy");
        asked.is_some_and(|v| v != 0)
    }

    /// A person has bought what city `index` makes. (The original's AI buys by a way of its own.)
    pub(crate) fn settle_production(&mut self, rules: &Rules, index: usize) {
        if self.locks_what_is_bought(rules) {
            self.cities[index].flags |= BOUGHT;
        }
    }

    /// Whether what is left of the shields stays when a city completes an item, though the original drops it.
    pub(crate) fn carries_over(&self, rules: &Rules, item: Item) -> bool {
        if self.corrections & SCENARIO_PRODUCTION == 0 {
            return false;
        }
        let values = rules
            .cosmic2_values("ProductionCarryOver")
            .unwrap_or_default();
        let value = if values.len() >= 3 {
            values[item as usize]
        } else {
            values.first().copied().unwrap_or(0)
        };
        value != 0
    }

    /// Whether Leonardo's Workshop leaves veterans what they are.
    pub(crate) fn renews_veterans(&self, rules: &Rules) -> bool {
        self.production_row(rules, "LWPreserveVeterancy")
            .is_some_and(|v| v != 0)
    }

    /// What a caravan's `revenue` brings in gold and in science.
    pub(crate) fn paid(&self, rules: &Rules, revenue: i32) -> (i32, i32) {
        let share = |name| {
            let percent = self.production_row(rules, name).unwrap_or(100) as i32;
            percent.wrapping_mul(revenue) / 100
        };
        (
            share("TradeGoldMultiplier"),
            share("TradeScienceMultiplier"),
        )
    }
}
