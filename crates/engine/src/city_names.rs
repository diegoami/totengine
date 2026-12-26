//! The names of new cities (#117, row 30): `0x4323af` of the unpatched `civ2.bak`, native-verified by
//! `tools/city_names_check.py` (`docs/evidence/city-names-vectors.txt`).
//!
//! Each of the 21 leaders has a counter. A new city counts it up and takes that line of the tribe's section of `City.txt`;
//! past the end the count goes on in `@EXTRA`, and past the end of that it starts again at the first name. Nobody
//! asks whether a city bears the name already. A tribe without a section gets no name.
//!
//! Engine policy: a file without `@EXTRA` begins again; the original reads through a null pointer there.

use std::collections::BTreeMap;

/// A name takes 15 characters and its end in the city's record.
const LONGEST: usize = 15;

/// The lists of a game's `City.txt`: that of its own folder, or the common one where the folder has none. A tribe that
/// the folder's file leaves out is not looked up in the common one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CityNames {
    /// By the title in capitals: the title's line and the names. The first section of a title counts.
    lists: BTreeMap<String, (String, Vec<String>)>,
}

impl CityNames {
    pub fn parse(text: &str) -> Self {
        let mut lists = BTreeMap::new();
        let lines: Vec<&str> = text.lines().map(str::trim_end).collect();
        for (at, line) in lines.iter().enumerate() {
            let Some(title) = line.strip_prefix('@') else {
                continue;
            };
            // An empty line ends a list as `@STOP` does.
            let names = lines[at + 1..]
                .iter()
                .take_while(|n| !n.is_empty() && !n.starts_with("@STOP"))
                .map(|n| n.to_string());
            lists
                .entry(title.to_uppercase())
                .or_insert_with(|| (line.to_string(), names.collect()));
        }
        Self { lists }
    }

    /// The next name for a city of the tribe with that plural, counting its counter up.
    pub fn next(&self, tribe: &str, counter: &mut u8) -> Option<String> {
        let own = self.lists.get(&tribe.to_uppercase());
        for _ in 0..2 {
            *counter = counter.wrapping_add(1);
            let (title, own) = own?;
            let extra = self.lists.get("EXTRA").map_or(&[][..], |(_, names)| names);
            // A counter that has run round stands on the title's own line.
            let line = std::iter::once(title).chain(own).chain(extra);
            if let Some(name) = line.skip(usize::from(*counter)).next() {
                return Some(name.chars().take(LONGEST).collect());
            }
            *counter = 0;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_city_names_vectors() {
        let text = |field: &str| (field != "-").then(|| field.replace('|', "\n").replace('_', " "));
        let (mut names, mut none, mut wrong) = (0, 0, Vec::new());
        for line in include_str!("../../../docs/evidence/city-names-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let (input, native) = line.split_once(" -> ").unwrap();
            let f: Vec<&str> = input.split(' ').collect();
            // The common file counts only where the game's folder has none.
            let lists = CityNames::parse(&text(f[0]).or(text(f[1])).unwrap_or_default());
            let mut counter: u8 = f[4].parse().unwrap();
            let mut ours = Vec::new();
            for _ in native.split(' ') {
                let name = lists.next(&f[2].replace('_', " "), &mut counter);
                names += usize::from(name.is_some());
                none += usize::from(name.is_none());
                let name = name.map_or("~".into(), |n| n.replace(' ', "_"));
                ours.push(format!("{name}:{counter}"));
            }
            if ours.join(" ") != native {
                wrong.push(format!(
                    "{input}\n native {native}\n ours   {}",
                    ours.join(" ")
                ));
            }
        }
        assert!(
            wrong.is_empty(),
            "{} differ\n{}",
            wrong.len(),
            wrong[..wrong.len().min(4)].join("\n")
        );
        assert!(names > 5000 && none > 1500, "{names} {none}");
    }

    /// Files keep the counters. In Hannibal they are what the four civs own; the Fall of Rome's Huns have named six of theirs.
    #[test]
    fn installed_files_keep_the_counters() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
            return;
        };
        for (path, counters) in [
            (
                "Scenario/Hannibal/Hannibal.scn",
                [(0, 45), (1, 31), (18, 8), (19, 18), (13, 0)],
            ),
            (
                "FallRome/ROMFALL.scn",
                [(0, 1), (1, 11), (13, 11), (17, 16), (18, 6)],
            ),
        ] {
            let Ok(bytes) = std::fs::read(home.join(path)) else {
                continue;
            };
            let sav = tot_kit::parse_sav(&bytes).unwrap();
            for (leader, count) in counters {
                assert_eq!(sav.name_counters[leader], count, "{path} leader {leader}");
            }
        }
    }
}
