//! The rules as scripts read and write them: single cells of the tables of `Rules.txt`. A changed cell is written as the
//! file would have it, so every rule of the engine that reads the table goes by it.

use tot_kit::Rules;

/// The columns of `@UNITS`, `@UNITS_ADVANCED`, `@TERRAIN`, `@IMPROVE` and `@CIVILIZE`.
pub mod column {
    pub const UNIT_UNTIL: usize = 1;
    pub const UNIT_DOMAIN: usize = 2;
    pub const UNIT_MOVE: usize = 3;
    pub const UNIT_RANGE: usize = 4;
    pub const UNIT_ATTACK: usize = 5;
    pub const UNIT_DEFENSE: usize = 6;
    pub const UNIT_HITS: usize = 7;
    pub const UNIT_FIRE: usize = 8;
    pub const UNIT_COST: usize = 9;
    pub const UNIT_HOLD: usize = 10;
    pub const UNIT_ROLE: usize = 11;
    pub const UNIT_PREREQ: usize = 12;
    pub const UNIT_FLAGS: usize = 13;
    pub const MASK_TRIBES: usize = 0;
    pub const MASK_MAPS: usize = 1;
    pub const MIN_BRIBE: usize = 2;
    pub const TRANSPORT_BUILD: usize = 3;
    pub const TRANSPORT_USE: usize = 4;
    pub const TRANSPORT_OWN: usize = 5;
    pub const FURTHER_FLAGS: usize = 6;
    pub const GROUND_MOVE: usize = 1;
    pub const GROUND_DEFENSE: usize = 2;
    /// Food; shields and trade follow.
    pub const GROUND_YIELD: usize = 3;
    pub const IRRIGATE: usize = 6;
    pub const MINE: usize = 10;
    pub const TRANSFORM: usize = 14;
    pub const CLOSED: usize = 15;
}

pub fn cell<'a>(rules: &'a Rules, section: &str, row: usize, column: usize) -> Option<&'a str> {
    let row = rules.section(section)?.rows.get(row)?;
    row.get(column).map(|c| c.trim())
}

/// The number a cell begins with; `2a`, `10h` and `1.` are numbers with their column's letter.
pub fn number(rules: &Rules, section: &str, row: usize, column: usize) -> i64 {
    let text = cell(rules, section, row, column).unwrap_or("");
    let end = text
        .char_indices()
        .find(|&(i, c)| !(c.is_ascii_digit() || i == 0 && (c == '-' || c == '+')));
    let text = &text[..end.map_or(text.len(), |(i, _)| i)];
    text.parse().unwrap_or(0)
}

/// Digits of 0 and 1, the last being bit 0.
pub fn bits(rules: &Rules, section: &str, row: usize, column: usize, without: i64) -> i64 {
    cell(rules, section, row, column)
        .and_then(|t| i64::from_str_radix(t, 2).ok())
        .unwrap_or(without)
}

/// A table that the file does not have.
pub fn no_rows(section: &str) -> tot_kit::Section {
    tot_kit::Section {
        name: section.to_string(),
        raw_lines: Vec::new(),
        rows: Vec::new(),
        comments: Vec::new(),
    }
}

pub fn set(rules: &mut Rules, section: &str, row: usize, column: usize, text: String) {
    if section == "UNITS_ADVANCED" {
        // A file without this table, or with a short one, means these for every type.
        let without = ["11111111", "0", "0", "0", "0", "0", "0"].map(String::from);
        let table = rules.sections.entry(section.to_string());
        let table = table.or_insert_with(|| no_rows(section));
        while table.rows.len() <= row {
            table.rows.push(without.to_vec());
            table.comments.push(String::new());
        }
    }
    let Some(table) = rules.sections.get_mut(section) else {
        return;
    };
    if section == "ATTACKS" {
        while table.rows.len() <= row {
            table.rows.push(Vec::new());
            table.comments.push(String::new());
        }
    }
    if let Some(row) = table.rows.get_mut(row) {
        if row.len() <= column {
            row.resize(column + 1, String::new());
        }
        row[column] = text;
    }
}

/// An advance as a cell names it: `nil` for none, `no` for never.
pub fn advance(rules: &Rules, section: &str, row: usize, column: usize) -> Option<usize> {
    match cell(rules, section, row, column)? {
        "nil" | "no" => None,
        raw => rules.advance_slot(raw),
    }
}

/// The three letters of an advance.
pub fn letters(advance: Option<usize>) -> String {
    let id = advance.and_then(|a| tot_kit::ADVANCE_IDS.get(a));
    id.map_or("nil", |id| *id).to_string()
}

/// A terrain by the letters of its remark in `@TERRAIN`, "Drt".
pub fn ground_letters(rules: &Rules, row: usize) -> String {
    let table = rules.section("TERRAIN");
    let remark = table.and_then(|t| t.comments.get(row)).map(|c| c.trim());
    remark.unwrap_or("").chars().take(3).collect()
}
