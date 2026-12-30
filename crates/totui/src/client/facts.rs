//! The Civilopedia by the Rules in force: the names, the figures, what a thing needs and allows, and the effects as the
//! installation's `Pedia.txt` words them. A scenario brings its own, with its author's words on a wonder; `Describe.txt`
//! is mostly the ordinary game's and speaks of other things then.
//!
//! What the original's pages have: `0x52c3dd` (advances), `0x56555d` (units), `0x5546fd` (improvements), `0x4cfd4a`
//! (grounds). Ours have the same in lines of words.

use super::figures::turns;
use super::*;
use engine::research::TechTree;
use std::collections::BTreeMap;
use tot_kit::Rules;

/// The blocks of `Pedia.txt` by their key.
pub(super) type Words = BTreeMap<String, Vec<String>>;

/// The advances that a line of `PEDIACIVFACTS` belongs to (`0x52d3f1` on).
const ADVANCE_FACTS: [&[usize]; 12] = [
    &[54, 15, 31, 71, 21],
    &[18],
    &[66],
    &[67],
    &[70],
    &[56],
    &[24],
    &[89],
    &[59],
    &[32],
    &[60],
    &[15],
];
/// The last line: "Cancels the effect of" a wonder.
const CANCELS: usize = 12;
const GROUNDS: usize = 11;
/// A file larger than this is not read.
const LARGEST: usize = 1 << 20;

pub(super) fn words_of(text: &str) -> Words {
    let mut all = Words::new();
    let mut key = None;
    for line in text.lines().map(str::trim_end) {
        if line.starts_with("@PEDIA") {
            key = Some(line[1..].to_string());
            all.entry(line[1..].to_string()).or_default();
        } else if let (Some(key), false) = (&key, line.starts_with(['@', ';'])) {
            let line = line.trim_start_matches('^').trim();
            if !line.is_empty() {
                all.entry(key.clone())
                    .or_default()
                    .push(line.replace("%%", "%"));
            }
        }
    }
    all
}

fn plain(name: &str) -> String {
    let name = name.to_lowercase();
    let name = name.strip_prefix("the ").unwrap_or(&name);
    name.chars().filter(|c| c.is_alphanumeric()).collect()
}

/// The two words name the same thing, but for an article, dots and a word more.
pub(super) fn same_name(a: &str, b: &str) -> bool {
    let (a, b) = (plain(a), plain(b));
    !a.is_empty() && !b.is_empty() && (a.contains(&b) || b.contains(&a))
}

/// A field of the Rules names an advance, none, or what nobody can learn.
enum Needs {
    Nothing,
    Advance(usize),
    Never,
}

/// `met`: a name that no advance has asks for nothing in this game, for things of this kind.
fn needs(rules: &Rules, raw: Option<&str>, met: bool) -> Needs {
    match raw.map(str::trim) {
        Some(raw) if met && TechTree::of(rules).lacks(raw) => Needs::Nothing,
        Some("nil") => Needs::Nothing,
        Some(raw) => match rules.advance_slot(raw) {
            Some(id) => Needs::Advance(id),
            None => Needs::Never,
        },
        None => Needs::Never,
    }
}

fn improvement_name(rules: &Rules, id: usize) -> Option<String> {
    let row = rules.section("IMPROVE")?.rows.get(id)?;
    row.first().map(|n| n.trim().to_string())
}

impl Client {
    /// Read when the Civilopedia opens.
    pub(super) fn read_pedia_words(&mut self) {
        let text = self.profile_text("Pedia.txt");
        let text = text.filter(|t| t.len() <= LARGEST);
        self.pedia_words = text.map(|t| words_of(&t)).unwrap_or_default();
    }

    /// The Rules' entries of a category by number and name, or nothing where the Rules have none: governments and concepts.
    /// What can never be had is left out unless the world has it.
    pub(super) fn rules_entries(&self, section: &str) -> Option<Vec<(usize, String)>> {
        let l = self.loaded.as_ref()?;
        let rules = l.session.rules_in_force();
        let v = self.view()?;
        let met = |unit| l.session.nobodys_advance_is_met(unit);
        let had = |raw: Option<&str>, unit| !matches!(needs(rules, raw, met(unit)), Needs::Never);
        let entries: Vec<(usize, String)> = match section {
            "ADVANCE" => {
                // Nobody can learn it, and the person has not begun with it.
                let never = |id: usize| {
                    let row = rules.section("CIVILIZE").and_then(|s| s.rows.get(id));
                    row.is_some_and(|r| {
                        [3, 4]
                            .iter()
                            .any(|&f| r.get(f).is_some_and(|f| f.trim() == "no"))
                    })
                };
                let known = |id: usize| {
                    let techs = v.observation.techs;
                    techs.get(id / 8).is_some_and(|b| b >> (id % 8) & 1 != 0)
                };
                // A file may have more rows than advances.
                let all = rules
                    .tech_defs()
                    .into_iter()
                    .take(rules.advances())
                    .enumerate();
                all.filter(|&(id, _)| known(id) || !never(id))
                    .map(|(id, t)| (id, t.name.trim().to_string()))
                    .collect()
            }
            "UNIT" => {
                let seen = |id: usize| {
                    let units = v.observation.units.iter();
                    let mut kinds = units.map(|u| usize::from(u.type_id));
                    kinds.any(|k| k == id)
                };
                let all = rules.unit_names().into_iter().enumerate();
                all.filter(|&(id, _)| had(rules.unit_prereq_raw(id), true) || seen(id))
                    .map(|(id, n)| (id, n.trim().to_string()))
                    .collect()
            }
            "IMPROVEMENT" | "WONDER" => {
                let ids = if section == "WONDER" { 40..68 } else { 1..40 };
                let own = |id: usize| {
                    let mut cities = v.observation.city_economy.iter();
                    id < 40 && cities.any(|c| c.buildings[id / 8] >> (id % 8) & 1 != 0)
                };
                ids.filter(|&id| had(rules.improvement_prereq_raw(id), false) || own(id))
                    .filter_map(|id| Some((id, improvement_name(rules, id)?)))
                    .collect()
            }
            "TERRAIN_AND_RESOURCE" => {
                let names = rules.base_terrain_names();
                let names = names.into_iter().take(GROUNDS).enumerate();
                names.map(|(id, n)| (id, n.trim().to_string())).collect()
            }
            _ => return None,
        };
        Some(entries.into_iter().filter(|e| !e.1.is_empty()).collect())
    }

    /// What the page of a thing says before its description.
    pub(super) fn facts(&self, section: &str, id: usize) -> Vec<String> {
        let Some(l) = &self.loaded else {
            return Vec::new();
        };
        let rules = l.session.rules_in_force();
        match section {
            "ADVANCE" => self.advance_facts(rules, id),
            "UNIT" => self.unit_facts(rules, id),
            "IMPROVEMENT" | "WONDER" => self.improvement_facts(rules, id),
            "TERRAIN_AND_RESOURCE" => ground_facts(rules, id),
            _ => Vec::new(),
        }
    }

    fn effect(&self, key: &str, line: usize) -> Option<String> {
        self.pedia_words.get(key)?.get(line).cloned()
    }

    fn needs_line(&self, rules: &Rules, raw: Option<&str>, unit: bool) -> String {
        let loaded = self.loaded.as_ref();
        let met = loaded.is_some_and(|l| l.session.nobodys_advance_is_met(unit));
        match needs(rules, raw, met) {
            Needs::Nothing => "Needs no advance.".into(),
            Needs::Advance(id) => format!("Needs {}.", self.rules_tech(rules, id)),
            Needs::Never => "Cannot be built.".into(),
        }
    }

    fn rules_tech(&self, rules: &Rules, id: usize) -> String {
        let name = rules.tech_defs().get(id).map(|t| t.name.trim().to_string());
        name.unwrap_or_else(|| self.tech_name(id))
    }

    fn advance_facts(&self, rules: &Rules, id: usize) -> Vec<String> {
        let techs = rules.tech_defs();
        let slot = |raw: &Option<String>| rules.advance_slot(raw.as_deref()?);
        let name = |id: usize| techs.get(id).map(|t| t.name.trim().to_string());
        let Some(tech) = techs.get(id) else {
            return Vec::new();
        };
        let needed: Vec<String> = tech
            .prereqs
            .iter()
            .filter_map(slot)
            .filter_map(name)
            .collect();
        let mut lines = vec![match needed.is_empty() {
            true => "Needs no advance.".into(),
            false => format!("Needs {}.", needed.join(" and ")),
        }];
        let leads = techs.iter().enumerate().filter_map(|(other, t)| {
            let [a, b] = [slot(&t.prereqs[0]), slot(&t.prereqs[1])];
            let with = match (a == Some(id), b == Some(id)) {
                (true, _) => b.filter(|&b| b != id),
                (_, true) => a,
                _ => return None,
            };
            let own = name(other).filter(|n| !n.is_empty())?;
            Some(match with.and_then(name) {
                Some(with) => format!("{own} (with {with})"),
                None => own,
            })
        });
        let needs_it = |raw: Option<&str>| matches!(needs(rules, raw, false), Needs::Advance(needed) if needed == id);
        let units = rules.unit_names().into_iter().enumerate();
        let units = units.filter(|&(u, _)| needs_it(rules.unit_prereq_raw(u)));
        let built = |ids: std::ops::Range<usize>| -> Vec<String> {
            ids.filter(|&i| needs_it(rules.improvement_prereq_raw(i)))
                .filter_map(|i| improvement_name(rules, i))
                .collect()
        };
        for (what, names) in [
            ("Leads to", leads.collect::<Vec<_>>()),
            ("Units", units.map(|(_, n)| n.trim().into()).collect()),
            ("Improvements", built(1..40)),
            ("Wonders", built(40..68)),
        ] {
            if !names.is_empty() {
                lines.push(format!("{what}: {}.", names.join(", ")));
            }
        }
        for (line, ids) in ADVANCE_FACTS.iter().enumerate() {
            if ids.contains(&id) {
                lines.extend(self.effect("PEDIACIVFACTS", line));
            }
        }
        for wonder in (0..28).filter(|&w| rules.wonder_expiry(w) == Some(id)) {
            let ours = || "Cancels the effect of".into();
            let words = self.effect("PEDIACIVFACTS", CANCELS);
            if let Some(name) = improvement_name(rules, 40 + wonder) {
                lines.push(format!("{} {name}.", words.unwrap_or_else(ours)));
            }
        }
        lines
    }

    fn unit_facts(&self, rules: &Rules, id: usize) -> Vec<String> {
        let n = |v: Option<u32>| v.unwrap_or(0);
        let rows = n(rules.cosmic_row(4)).max(1);
        let mut lines = vec![
            format!(
                "Attack {} · Defence {} · Moves {} · Hit points {} · Firepower {}",
                n(rules.unit_attack(id)),
                n(rules.unit_defense(id)),
                n(rules.unit_move(id)),
                n(rules.unit_hits(id)),
                n(rules.unit_firepower(id))
            ),
            format!("Cost {} shields.", n(rules.unit_cost(id)) * rows),
            self.needs_line(rules, rules.unit_prereq_raw(id), true),
        ];
        match n(rules.unit_range(id)) {
            0 => {}
            range => lines.push(format!("Must land every {}.", turns(range))),
        }
        match n(rules.unit_hold(id)) {
            0 => {}
            1 => lines.push("Carries one unit.".into()),
            hold => lines.push(format!("Carries {hold} units.")),
        }
        let flags = n(rules.unit_flags(id));
        let effects = (0..15).filter(|bit| flags >> bit & 1 != 0);
        lines.extend(effects.filter_map(|bit| self.effect("PEDIAUNITFACTS", bit)));
        lines
    }

    fn improvement_facts(&self, rules: &Rules, id: usize) -> Vec<String> {
        let n = |v: Option<u32>| v.unwrap_or(0);
        let rows = n(rules.cosmic_row(4)).max(1);
        let mut lines = Vec::new();
        // Capitalization costs nothing.
        if id != 39 {
            let cost = n(rules.improvement_cost(id)) * rows;
            lines.push(match id {
                40.. => format!("Cost {cost} shields."),
                _ => format!(
                    "Cost {cost} shields · maintenance {} gold a turn.",
                    n(rules.improvement_upkeep(id))
                ),
            });
        }
        lines.push(self.needs_line(rules, rules.improvement_prereq_raw(id), false));
        if let Some(end) = id.checked_sub(40).and_then(|w| rules.wonder_expiry(w)) {
            lines.push(format!(
                "Loses its effect with {}.",
                self.rules_tech(rules, end)
            ));
        }
        let effect = self.pedia_words.get(&format!("PEDIAIMPROVE{id}"));
        lines.extend(effect.map(|e| e.join(" ")).filter(|e| !e.is_empty()));
        lines
    }
}

fn yields(rules: &Rules, row: usize) -> String {
    let n = |kind| rules.terrain_yield(row, kind).unwrap_or(0);
    format!("food {}, shields {}, trade {}", n(0), n(1), n(2))
}

fn ground_facts(rules: &Rules, id: usize) -> Vec<String> {
    let Some(row) = rules.section("TERRAIN").and_then(|s| s.rows.get(id)) else {
        return Vec::new();
    };
    let field = |i: usize| row.get(i).map_or("", |f| f.trim());
    let number = |i: usize| field(i).parse::<i32>().unwrap_or(0);
    let names = rules.base_terrain_names();
    let becomes = |i: usize| {
        let abbreviations = rules.section("TERRAIN").map(|s| &s.comments);
        let at = abbreviations?.iter().take(GROUNDS);
        let mut at = at.map(|c| c.trim());
        let at = at.position(|c| c.eq_ignore_ascii_case(field(i)))?;
        names.get(at).map(|n| n.trim().to_string())
    };
    let bonus = |half: i32| match half {
        2 => String::new(),
        _ => format!(" · defence {:+}%", (half - 2) * 50),
    };
    let mut lines = vec![
        format!("Yields {}.", yields(rules, id)),
        format!("Move cost {}{}.", number(1), bonus(number(2))),
    ];
    for (name, at, gives) in [("Irrigation", 6, "food"), ("Mining", 10, "shields")] {
        let effect = if field(at).eq_ignore_ascii_case("yes") {
            format!("{:+} {gives}", number(at + 1))
        } else if let Some(ground) = becomes(at) {
            format!("turns it into {ground}")
        } else {
            continue;
        };
        let work = turns(number(at + 2).max(0) as u32);
        lines.push(format!("{name}: {effect}, {work} of work."));
    }
    if let Some(ground) = becomes(14) {
        lines.push(format!("Engineers can turn it into {ground}."));
    }
    let special = |kind: usize| {
        let row = kind * GROUNDS + id;
        let name = rules.section("TERRAIN")?.rows.get(row)?.first()?.trim();
        let gives = (0..3).any(|kind| rules.terrain_yield(row, kind).is_some_and(|n| n > 0));
        let new = gives && plain(name) != plain(names.get(id)?);
        new.then(|| format!("{name}: {}.", yields(rules, row)))
    };
    lines.extend([1, 2].into_iter().filter_map(special));
    lines
}
