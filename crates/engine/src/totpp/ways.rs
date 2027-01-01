//! ToTPP's movement rows: `RailroadMultiplier`, `RiverMultiplier`, `AlpineMultiplier` and `RoadMultiplier`.
//!
//! **Written** `Name, 1, N`: N squares that way make a move; 0, each costs what its ground costs; below 0, it costs
//! nothing. `Name, 0, N` is no row. With `MovementMultipliers, 1` a railroad and a river may be written `Name, N`, and
//! the roads are those of the first row of `@COSMIC`, whatever `RoadMultiplier` says.
//!
//! **Counted.** A move has the least number of parts that every N above 0 divides, 15 in the Fall of Rome (roads 3,
//! railroads 5). A way without a row costs what it does in the original: nothing by rail, else the parts divided by the
//! first row of `@COSMIC`, rounded down.
//!
//! **Where.** Only the step itself goes by it (`0x54e9e2..0x54eb32`), and everything that counts in moves. The searches
//! for a route, a person's and the AI's, are the unpatched original's: to them a square by road costs one part and by
//! rail none. Read in `TOTPP.dll` 0.18.4 (`0x10018290`, `0x10018330`) and checked by `tools/totpp_movement_check.py`.
//! The library also holds a type's whole movement to a byte; no type of the scenarios we have comes near.

use tot_kit::Rules;

/// What a step costs along a way: so many parts of a move, or what the ground costs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cost {
    Parts(u32),
    Ground,
}

/// The parts of a move, and what a step costs along each way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ways {
    pub parts: u32,
    pub rail: Cost,
    pub river: Cost,
    /// For a type to which all squares are road (flag `0x200`).
    pub alpine: Cost,
    pub road: Cost,
}

/// N of each row that holds, rail, river, alpine, road.
type Rates = [Option<i64>; 4];
const NAMES: [&str; 4] = [
    "RailroadMultiplier",
    "RiverMultiplier",
    "AlpineMultiplier",
    "RoadMultiplier",
];
const RAIL: usize = 0;
const ROAD: usize = 3;

fn rates(rules: &Rules) -> Rates {
    let short = rules.cosmic2("MovementMultipliers").unwrap_or(0) != 0;
    std::array::from_fn(|way| {
        if short && way == ROAD {
            return Some(i64::from(crate::movement::road_steps(rules)));
        }
        // The library holds every value to -1..100.
        let value =
            |i: usize| Some(rules.cosmic2_values(NAMES[way])?.get(i)?.clamp(&-1, &100)).copied();
        let first = value(0)?;
        match value(1) {
            None if way < 2 => short.then_some(first),
            second => (first != 0).then_some(second.unwrap_or(0)),
        }
    })
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// The movement these rules ask for; without a row that holds, the original's. Every step asks, so it is kept with the rules.
pub fn ways(rules: &Rules) -> Ways {
    *rules.sections.kept(|| read(rules))
}

fn read(rules: &Rules) -> Ways {
    let (rates, road_steps) = (rates(rules), crate::movement::road_steps(rules));
    let parts = if rates.iter().all(Option::is_none) {
        road_steps
    } else {
        let above = rates
            .iter()
            .flatten()
            .filter_map(|&n| u32::try_from(n).ok());
        above
            .filter(|&n| n > 0)
            .fold(1, |parts, n| parts / gcd(parts, n) * n)
    };
    let cost = |way: usize| match rates[way] {
        None if way == RAIL => Cost::Parts(0),
        None => Cost::Parts(parts / road_steps),
        Some(0) => Cost::Ground,
        Some(n) => Cost::Parts(u32::try_from(n).map_or(0, |n| parts / n)),
    };
    Ways {
        parts,
        rail: cost(0),
        river: cost(1),
        alpine: cost(2),
        road: cost(3),
    }
}

/// The rows that make a step cost another share of a move than in the original.
pub(super) fn asked(rules: &Rules) -> Vec<&'static str> {
    let normal = i64::from(crate::movement::road_steps(rules));
    let rates = rates(rules);
    (0..4)
        .filter(|&way| match rates[way] {
            None => false,
            Some(n) if way == RAIL => n >= 0,
            Some(n) => n != normal,
        })
        .map(|way| NAMES[way])
        .collect()
}
