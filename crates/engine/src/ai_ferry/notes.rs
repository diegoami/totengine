//! The original AI's note tables (#114): the plan-note clear `0x4792e5`, the plan-note writer `0x479afc` and the AI-note writer
//! `0x4796d0`, with their table shifts `0x479483` and `0x4793d9` and the unit test `0x56ca80`, from the unpatched `civ2.bak`
//! routines called natively by `tools/ai_notes_check.py` over random tables (evidence README §The AI note tables).
//!
//! A civ keeps two tables of 8-byte entries (x, y, map, kind, value): 48 AI notes (`0x5f73b2`) and, right after them, 16 plan notes
//! (`0x5f7532`). An empty entry has kind -1. Both writers keep the table in descending value order: a note already held (same x, y,
//! map and kind) with a value at least as large changes nothing; else it goes where the first entry with a smaller value, or no kind,
//! is. The plan notes move the entries from there down one (the last falls off, `0x479483`); the AI notes move only the run of held
//! entries that starts there, into the first empty entry after it (`0x4793d9`, recursive), so an empty entry stops the move.
//!
//! * [`plan_clear`] (`0x4792e5(civ, kind, x, y, radius)`) empties the plan notes of that kind within `radius` of the tile
//!   (`0x566dad`): kind -1 and value 0.
//! * [`plan_note`] (`0x479afc(civ, x, y, map, kind, value)`) writes a plan note.
//! * [`WorldState::ai_note`] (`0x4796d0(civ, x, y, kind, value, map)`): as `plan_note` on the 48 AI notes, and, first, for the civ the
//!   byte `0x607655` names, when it is not human and the kind is 2 or 3: every live unit of the civ on that map that is on the map,
//!   is not on orders 3 and has moves left (`0x56ca80`), whose type's role byte (`+0x12`) is the kind, on the landmass of the tile and
//!   with moves left at least twice its distance (`0x566dad`) to it, gets go-to orders (`0x0c`) to the tile.
//!
//! **Not wired.** The moves left of each unit (`0x568f99`) are an input.

use super::AiSlot;
use crate::placement::diamond_distance;
use crate::site::SiteMap;
use crate::WorldState;
use tot_kit::Rules;

/// `0x4792e5`: empty the plan notes of `kind` within `radius` of `(x, y)`.
pub fn plan_clear(
    world: &WorldState,
    plan: &mut [AiSlot],
    kind: i32,
    (x, y): (i32, i32),
    radius: i32,
) {
    let sites = SiteMap::from_world(world);
    for slot in plan.iter_mut().take(16) {
        if i32::from(slot.kind) == i32::from(kind as i8)
            && diamond_distance(
                sites.width,
                sites.flat,
                x,
                y,
                i32::from(slot.x),
                i32::from(slot.y),
            ) <= radius
        {
            slot.kind = -1;
            slot.value = 0;
        }
    }
}

/// The shared insertion: nothing when the note is already held with a value at least as large; else the note is written where it
/// belongs in the first `len` entries.
fn insert(table: &mut [AiSlot], len: usize, note: AiSlot) {
    let n = len.min(table.len());
    let table = &mut table[..n];
    for slot in table.iter() {
        if i32::from(slot.x) == i32::from(note.x)
            && i32::from(slot.y) == i32::from(note.y)
            && i32::from(slot.map) == i32::from(note.map)
            && slot.kind == note.kind
            && slot.value >= note.value
        {
            return;
        }
    }
    for i in 0..table.len() {
        if table[i].value >= note.value && table[i].kind != -1 {
            continue;
        }
        if len == 48 {
            shift_run(table, i);
        } else {
            for j in (i..table.len() - 1).rev() {
                table[j + 1] = table[j];
            }
        }
        table[i] = note;
        return;
    }
}

/// `0x4793d9(civ, i)`: move the run of held entries that starts at `i` down by one, into the empty entry that ends it (or over
/// the last entry); an empty entry at `i` stops it, and so does `i >= 47`.
fn shift_run(table: &mut [AiSlot], i: usize) {
    if i >= 47 || table[i].kind == -1 {
        return;
    }
    shift_run(table, i + 1);
    table[i + 1] = table[i];
}

/// `0x479afc`: write a plan note.
pub fn plan_note(plan: &mut [AiSlot], (x, y): (i32, i32), map: i32, kind: i32, value: i32) {
    insert(
        plan,
        16,
        AiSlot {
            x: x as i16,
            y: y as i16,
            map: map as i16,
            kind: kind as i8,
            value: value as i8,
        },
    );
}

impl WorldState {
    /// `0x4796d0`: write an AI note; returns the units sent to the tile (`(slot, x, y)`).
    #[allow(clippy::too_many_arguments)]
    pub fn ai_note(
        &mut self,
        rules: &Rules,
        ai: &mut [AiSlot],
        civ: i32,
        (x, y): (i32, i32),
        kind: i32,
        value: i32,
        map: i32,
        active: i32,
        moves_left: &[i32],
    ) -> Vec<(usize, i32, i32)> {
        let note = AiSlot {
            x: x as i16,
            y: y as i16,
            map: map as i16,
            kind: kind as i8,
            value: value as i8,
        };
        if ai.iter().take(48).any(|s| {
            i32::from(s.x) == i32::from(note.x)
                && i32::from(s.y) == i32::from(note.y)
                && i32::from(s.map) == i32::from(note.map)
                && s.kind == note.kind
                && s.value >= note.value
        }) {
            return Vec::new();
        }
        let mut sent = Vec::new();
        if active == civ && self.human_mask >> (civ & 7) & 1 == 0 && (kind == 2 || kind == 3) {
            let sites = SiteMap::from_world(self);
            for u in 0..self.units.len() {
                let unit = &self.units[u];
                if unit.id == 0 || i32::from(unit.owner as i8) != civ {
                    continue;
                }
                let left = moves_left.get(u).copied().unwrap_or(0);
                // `0x56ca80`: on the map, not on orders 3, with moves left.
                if unit.orders == 3 || left == 0 {
                    continue;
                }
                if i32::from(rules.unit_role(usize::from(unit.type_id)).unwrap_or(0) as i8) != kind
                {
                    continue;
                }
                let (ux, uy) = (i32::from(unit.x), i32::from(unit.y));
                if sites.landmass(ux, uy, 0) != sites.landmass(x, y, 0) {
                    continue;
                }
                let distance = diamond_distance(sites.width, sites.flat, x, y, ux, uy);
                if left >= 2 * distance {
                    sent.push((u, x, y));
                }
            }
            for &(u, gx, gy) in &sent {
                self.units[u].orders = 0x0c;
                self.units[u].goto = Some((gx as u16, gy as u16));
            }
        }
        insert(ai, 48, note);
        sent
    }
}

#[cfg(test)]
mod tests {
    //! The replay of `docs/evidence/ai-notes-vectors.txt`.
    use super::*;
    use crate::ai_ferry::ring::tests::{nums, ring_world};
    use std::collections::BTreeMap;

    fn slots(field: &str) -> Vec<AiSlot> {
        crate::ai_ferry::settler::tests::ai_slots_of(field)
    }

    #[test]
    fn native_notes_vectors() {
        let base = crate::boot(&crate::tests_support::synthetic_save(), 1);
        let zero = vec!["0"; 64].join(",");
        let (mut sent_cases, mut changed, mut seen) =
            (0usize, 0usize, BTreeMap::<String, usize>::new());
        for line in include_str!("../../../../docs/evidence/ai-notes-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#') && !l.is_empty())
        {
            let (case, outcome) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = case.split_whitespace().collect();
            assert_eq!(f.len(), 7, "{}", &line[..60.min(line.len())]);
            let head: Vec<&str> = f[0].split(',').collect();
            let g: Vec<i64> = head[1..].iter().map(|v| nums(v)[0]).collect();
            let mut w = ring_world(&base, "-", f[1], f[2], &zero);
            w.human_mask = g[8] as u8;
            // The roles: every type's role byte; the moves left by unit slot.
            let mut role = [0usize; 50];
            for r in f[3].split(',') {
                let (t, v) = r.split_once(':').unwrap();
                role[t.parse::<usize>().unwrap()] = v.parse().unwrap();
            }
            let roles: Vec<(usize, usize)> = role.iter().copied().enumerate().collect();
            let rules = notes_rules(&roles);
            let mut moves = vec![0i32; 16];
            for m in f[4].split(',') {
                let (s, v) = m.split_once(':').unwrap();
                moves[s.parse::<usize>().unwrap()] = v.parse().unwrap();
            }
            let (civ, x, y, kind, value, map, radius, active) = (
                g[0] as i32,
                g[1] as i32,
                g[2] as i32,
                g[3] as i32,
                g[4] as i32,
                g[5] as i32,
                g[6] as i32,
                g[7] as i32,
            );
            let (mut ai, mut plan) = (slots(f[5]), slots(f[6]));
            let mut sent = Vec::new();
            match head[0] {
                "plan_clear" => plan_clear(&w, &mut plan, kind, (x, y), radius),
                "plan_note" => plan_note(&mut plan, (x, y), map, kind, value),
                _ => {
                    sent = w.ai_note(
                        &rules,
                        &mut ai,
                        civ,
                        (x, y),
                        kind,
                        value,
                        map,
                        active,
                        &moves,
                    )
                }
            }
            let want: Vec<&str> = outcome.split_whitespace().collect();
            let short = &line[..line.len().min(200)];
            assert_eq!(want[0], enc(&ai), "ai\n{short}");
            assert_eq!(want[1], enc(&plan), "plan\n{short}");
            // The probe lists the units in its own order; compare them sorted.
            let mut calls: Vec<String> = sent
                .iter()
                .map(|&(u, _, _)| {
                    let unit = &w.units[u];
                    let (gx, gy) = unit
                        .goto
                        .map_or((-1, -1), |(a, b)| (i32::from(a), i32::from(b)));
                    format!("{u}:{:x}:{gx}:{gy}", unit.orders)
                })
                .collect();
            calls.sort();
            let mut want_sent: Vec<&str> = want[3].split('+').filter(|c| *c != "-").collect();
            want_sent.sort();
            assert_eq!(want_sent, calls, "sent\n{short}");
            sent_cases += usize::from(!sent.is_empty());
            changed += usize::from(want[0] != f[5] || want[1] != f[6]);
            *seen.entry(head[0].to_string()).or_default() += 1;
        }
        assert_eq!(
            (sent_cases, changed, seen),
            (
                76,
                1376,
                BTreeMap::from([
                    ("ai_note".to_string(), 1195),
                    ("plan_clear".to_string(), 422),
                    ("plan_note".to_string(), 383)
                ])
            )
        );
    }

    fn enc(table: &[AiSlot]) -> String {
        table
            .iter()
            .map(|s| {
                format!(
                    "{:04x}{:04x}{:04x}{:04x}{:04x}",
                    s.x as u16,
                    s.y as u16,
                    s.map as u16,
                    s.kind as i16 as u16,
                    s.value as i16 as u16
                )
            })
            .collect::<Vec<_>>()
            .join("+")
    }

    fn notes_rules(roles: &[(usize, usize)]) -> Rules {
        let mut text = String::from("@COSMIC\n3 ; Road movement multiplier\n\n@UNITS\n");
        let mut advanced = String::from("@UNITS_ADVANCED\n");
        for &(id, role) in roles {
            text += &format!("Unit{id},nil,0,1,0,1a,1d,1h,1f,1,0,{role},nil,000000000000000\n");
            advanced += "11111111,0,0,0,0,0,00000000\n";
        }
        text += "\n@TERRAIN\n";
        for _ in 0..11 {
            text += "T,1,1,0,0,0,no,0,0,0,no,0,0,0,no,no\n";
        }
        text += "\n";
        text += &advanced;
        tot_kit::parse_rules(&text)
    }
}
