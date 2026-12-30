//! Rules and units that a scenario may have and the port did not expect. The owner's survey of 196 scenarios found four
//! kinds: in Mafia, Warring States and Napoleon I the original's AI chose nothing to build, in Frederick the Great a unit
//! lost its turn.

use crate::WorldState;
use tot_kit::Rules;

/// The correction ([`WorldState::corrected`]) by which
/// * the rows of `@COSMIC` stay within the bounds of the original's reader (`0x412a2c`, [`BOUNDS`]), which ToTPP leaves as
///   they are; a road multiplier of 0 was taken for 3, and no city chose anything;
/// * a computer's land unit with the role of a transport goes on when its Go To is broken off (`0x5125a8`); it lost its
///   move;
/// * units of ToTPP's kinds past the 127th are counted among a civ's units; one alive kept every city from choosing;
/// * a type's allowance is a byte without a sign and has no more than 255 parts ([`whole_moves`]), as ToTPP makes it
///   (`0x485bb9`, `0x10018513`); the original reads a signed one, and divides by zero for 20 moves of 12 parts.
///
/// Only games whose Rules have one of these ask for it.
pub(crate) const ODD_RULES: u64 = 1 << 35;

/// The least and the greatest value of the first thirty rows of `@COSMIC`. The food box has an even number of rows.
const BOUNDS: [(i64, i64); 30] = {
    let mut bounds = [(-100, 100); 30];
    let first = [
        (1, 10),
        (1, 100),
        (0, 10),
        (4, 20),
        (4, 20),
        (0, 10),
        (0, 10),
        (4, 12),
        (10, 100),
        (4, 50),
        (4, 50),
        (3, 10),
        (5, 100),
        (0, 8),
        (0, 8),
        (0, 8),
        (1, 20),
        (0, 100),
        (0, 100),
        (4, 100),
        (25, 200),
        (0, 10),
    ];
    let mut row = 0;
    while row < first.len() {
        bounds[row] = first[row];
        row += 1;
    }
    bounds
};
const FOOD_ROWS: usize = 3;
/// Communism's palace distance: the Rules that come with the game say 0, which the original reads as 1.
const PALACE_DISTANCE: usize = 16;

/// The rows that the original reads otherwise than the file has them.
fn rows_out_of_bounds(rules: &Rules) -> Vec<(usize, i64)> {
    let rows = rules.section("COSMIC").map_or(&[][..], |s| &s.rows);
    (rows.iter().zip(BOUNDS).enumerate())
        .filter_map(|(at, (row, (least, most)))| {
            let value: i64 = row.first()?.trim().parse().ok()?;
            let mut kept = value.clamp(least, most);
            if at == FOOD_ROWS {
                kept += kept % 2;
            }
            (kept != value).then_some((at, kept))
        })
        .collect()
}

/// The rows of `@COSMIC` as the original reads them.
pub(crate) fn keep_bounds(rules: &mut Rules) {
    for (row, kept) in rows_out_of_bounds(rules) {
        rules.set_cosmic_row(row, kept);
    }
}

/// The palace distance alone, for the generated games ([`crate::newgame::AS_ORIGINAL`]).
pub(crate) fn keep_palace_distance(rules: &mut Rules) {
    let rows = rows_out_of_bounds(rules).into_iter();
    for (row, kept) in rows.filter(|&(row, _)| row == PALACE_DISTANCE) {
        rules.set_cosmic_row(row, kept);
    }
}

/// A type's allowance in parts of a move: as many whole moves as a byte holds.
pub(crate) fn whole_moves(allowance: u32, parts: u32) -> u32 {
    if allowance > 255 {
        255 - 255 % parts.max(1)
    } else {
        allowance
    }
}

pub(crate) fn useful_corrections(rules: &Rules) -> u64 {
    let parts = crate::totpp::ways::ways(rules).parts;
    let porter = |t| rules.unit_role(t) == Some(4) && rules.unit_domain(t) == Some(0);
    let quick = |t| rules.unit_move(t).unwrap_or(0).saturating_mul(parts) > 127;
    let rows = rows_out_of_bounds(rules);
    // The palace distance alone would have every game ask, for next to nothing: a corruption of 3 in 140.
    let odd = rows.iter().any(|&(row, _)| row != PALACE_DISTANCE)
        || rules.unit_types() > 127
        || (0..rules.unit_types()).any(|t| porter(t) || quick(t));
    let steps = if rows.iter().any(|&(row, kept)| row == 0 && kept != 3) {
        crate::movement::ROAD_STEPS
    } else {
        0
    };
    (if odd { ODD_RULES } else { 0 }) | steps
}

impl WorldState {
    pub(crate) fn knows_odd_rules(&self) -> bool {
        self.corrections & ODD_RULES != 0
    }

    /// The moves of a type, as many as a byte holds the parts of.
    pub fn whole_moves_of(&self, rules: &Rules, type_id: usize) -> u32 {
        let moves = rules.unit_move(type_id).unwrap_or(0);
        let parts = self.movement_parts(rules);
        if self.knows_odd_rules() {
            whole_moves(moves.saturating_mul(parts), parts) / parts.max(1)
        } else {
            moves
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/odd-rules-vectors.txt");

    fn rows(word: &str) -> impl Iterator<Item = Vec<&str>> + '_ {
        (VECTORS.lines())
            .map(|line| line.split(' ').collect::<Vec<_>>())
            .filter(move |row| row[0] == word)
            .map(|row| row[1..].to_vec())
    }

    #[test]
    fn native_rows_of_cosmic() {
        let mut count = 0;
        for row in rows("rows") {
            let file: Vec<&str> = row[0].split(',').collect();
            let mut rules = tot_kit::parse_rules(&format!("@COSMIC\n{}\n", file.join("\n")));
            keep_bounds(&mut rules);
            let kept = rules.section("COSMIC").unwrap().rows.iter();
            let kept: Vec<&str> = kept.map(|cells| cells[0].as_str()).collect();
            assert_eq!(kept.join(","), row[1], "{row:?}");
            assert_eq!(rows_out_of_bounds(&rules), []);
            count += 1;
        }
        assert_eq!(count, 142);
    }

    fn two(word: &str) -> [i32; 2] {
        let mut numbers = word.split(',').map(|n| n.parse().unwrap());
        [numbers.next().unwrap(), numbers.next().unwrap()]
    }

    /// The original's reading in older games, and ToTPP's, with [`ODD_RULES`].
    #[test]
    fn native_pace() {
        let points = |allowance: i32, unit: i32| 1_000_000i32.checked_div(allowance / unit + 1);
        let (mut count, mut faults) = (0, 0);
        for row in rows("pace") {
            let [allowance, unit] = two(row[0]);
            let native = row[1].parse().ok();
            assert_eq!(
                points(i32::from(allowance as u8 as i8), unit),
                native,
                "{row:?}"
            );
            faults += usize::from(native.is_none());
        }
        for row in rows("totpp-pace") {
            let [allowance, unit] = two(row[0]);
            assert_eq!(points(allowance, unit), row[1].parse().ok(), "{row:?}");
            count += 1;
        }
        assert_eq!((count, faults), (395, 5));
    }

    #[test]
    fn native_whole_moves() {
        let mut capped = 0;
        for row in rows("limit") {
            let [moves, parts] = two(row[0]).map(|n| n as u32);
            assert_eq!(
                whole_moves(moves * parts, parts).to_string(),
                row[1],
                "{row:?}"
            );
            capped += usize::from(moves * parts > 255);
        }
        assert!(capped > 60, "{capped}");
    }
}
