//! The table of how the original's AI fares in the scenarios when it plays every side (`docs/play/standard.json`): what the
//! start screen and a scenario's page say where no program of ours is a partner. Without a count nothing is said.

use crate::programs::Which;
use serde::Deserialize;
#[cfg(not(test))]
use std::sync::OnceLock;

#[cfg(not(test))]
const TABLE: &str = include_str!("../../../docs/play/standard.json");

/// The games of one side.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Side {
    pub civ: u8,
    pub won: u32,
    #[serde(default)]
    pub drawn: u32,
    pub of: u32,
    /// The most points it had at the end, where points decide.
    #[serde(default)]
    pub best: Option<i32>,
}

impl Side {
    /// Better is more won, then more drawn, then more points.
    fn worth(&self) -> (u32, u32, i32) {
        let part = |n: u32| n * 1000 / self.of.max(1);
        (part(self.won), part(self.drawn), self.best.unwrap_or(0))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Counted {
    /// As the installation has it: `FallRome/ROMFALL.scn`.
    pub scenario: String,
    /// What that is in any other folder ([`Which`]).
    #[serde(default, deserialize_with = "crate::programs::hex")]
    pub mark: Option<u64>,
    /// The points of a marginal victory.
    #[serde(default)]
    pub needed: Option<i32>,
    pub difficulty: u8,
    pub barbarians: u8,
    pub sides: Vec<Side>,
}

/// All of them, and under which conditions they were played.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Table {
    pub build: String,
    pub day: String,
    pub against: String,
    #[serde(default)]
    pub seeds: String,
    pub scenarios: Vec<Counted>,
}

#[cfg(not(test))]
pub fn table() -> &'static Table {
    static TABLES: OnceLock<Table> = OnceLock::new();
    TABLES.get_or_init(|| serde_json::from_str(TABLE).unwrap_or_default())
}

#[cfg(test)]
thread_local! {
    /// A test brings its own count, for the games that are played change.
    static MADE_UP: std::cell::Cell<Option<&'static Table>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
pub fn table() -> &'static Table {
    static NONE: std::sync::LazyLock<Table> = std::sync::LazyLock::new(Table::default);
    MADE_UP.get().unwrap_or(&NONE)
}

#[cfg(test)]
pub(crate) fn made_up(text: &str) {
    MADE_UP.set(Some(Box::leak(Box::new(
        serde_json::from_str(text).unwrap(),
    ))));
}

/// The count of a scenario.
pub fn of<'a>(which: impl Into<Which<'a>>) -> Option<&'static Counted> {
    let rows = (which.into()).rows(&table().scenarios, |c| (&c.scenario, c.mark));
    rows.into_iter().find(|c| !c.sides.is_empty())
}

impl Counted {
    pub fn side(&self, civ: u8) -> Option<&Side> {
        self.sides.iter().find(|s| s.civ == civ && s.of > 0)
    }

    /// How the games ended for a civilization. Where another one's objectives decide, its defeats are this one's victories
    /// and the other way round, as the engine's verdict has it (`engine::victory::objective_verdict`).
    pub fn ended(&self, civ: u8, decides: Option<u8>) -> Option<Side> {
        let deciding = decides.filter(|&d| d != civ).and_then(|d| self.side(d));
        let Some(other) = deciding else {
            return self.side(civ).cloned();
        };
        Some(Side {
            civ,
            won: other.of.saturating_sub(other.won + other.drawn),
            drawn: other.drawn,
            of: other.of,
            // The points are the other's.
            best: None,
        })
    }

    /// The side of which a card speaks: `person`, which is meant to be played, where one side's objectives decide for all;
    /// where each is judged by its own, the best one.
    fn judged(&self, decides: Option<u8>, person: Option<u8>) -> Option<Side> {
        match decides {
            Some(deciding) => self.ended(person.unwrap_or(deciding), decides),
            None => (self.sides.iter())
                .filter(|s| s.of > 0)
                .max_by_key(|s| (s.worth(), std::cmp::Reverse(s.civ)))
                .cloned(),
        }
    }

    /// By what the scenarios are sorted: the share of games that it won, then drew.
    pub fn share(&self, decides: Option<u8>, person: Option<u8>) -> Option<(u32, u32)> {
        let worth = self.judged(decides, person)?.worth();
        Some((worth.0, worth.1))
    }

    /// The line of a card. The side is called as `named` says, unless it is the one that is played and decides as well.
    pub fn card(
        &self,
        decides: Option<u8>,
        person: Option<u8>,
        named: impl Fn(u8) -> Option<String>,
    ) -> Option<String> {
        let side = self.judged(decides, person)?;
        let plain = decides == Some(side.civ);
        let whose = named(side.civ).filter(|_| !plain);
        let whose = whose.map_or_else(String::new, |n| format!(" as {n}"));
        let of = side.of;
        Some(match (side.won, side.drawn) {
            // Of a side that decides, or of all: then it is nobody's.
            (0, 0) if plain || decides.is_none() => "No AI wins this yet".into(),
            (0, 0) => format!("Standard AI · never wins{whose}"),
            (0, drawn) => format!("Standard AI · draws {drawn} of {of}{whose}"),
            (won, _) => format!("Standard AI · wins {won} of {of}{whose}"),
        })
    }

    /// What a computer's side has before a person's at that level, for the figures are a computer's: it never pays for its
    /// buildings, and what it builds costs 13 rows less the level ([`engine::production`]) in place of 10, two more at the easiest.
    pub fn footing(&self) -> String {
        let levels = crate::programs::levels(self.difficulty, self.barbarians);
        let level = levels.split(" with ").next().unwrap_or_default();
        match self.difficulty {
            4.. => format!(
                "A computer's side has advantages on {level} that yours has not: no upkeep, cheaper building."
            ),
            3 => format!(
                "A computer's side has an advantage on {level} that yours has not: no upkeep."
            ),
            _ => format!(
                "A computer's side is not on your footing on {level}: it pays no upkeep, but building costs it more."
            ),
        }
    }

    /// The sentence about a side. Points are said only of a side that is judged by its own.
    pub fn sentence(&self, civ: u8, decides: Option<u8>) -> Option<String> {
        let side = self.ended(civ, decides)?;
        if side.won > 0 {
            return Some(format!(
                "As a computer's side the standard AI wins {} of {} games with it",
                side.won, side.of
            ));
        }
        let mut out = "As a computer's side the standard AI never wins with it".to_string();
        if side.drawn > 0 {
            out += &format!(", and draws {} of {} games", side.drawn, side.of);
        }
        if let (Some(best), Some(needed)) = (side.best, self.needed) {
            out += &format!(": best {best} of {needed} points");
        }
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_in_the_documents_can_be_read() {
        let text = include_str!("../../../docs/play/standard.json");
        let table: Table = serde_json::from_str(text).expect("standard.json");
        for c in &table.scenarios {
            assert!(c.difficulty < 6 && c.barbarians < 4, "{}", c.scenario);
            for s in &c.sides {
                assert!((1..8).contains(&s.civ) && s.won + s.drawn <= s.of);
            }
        }
        let counted = !table.scenarios.is_empty();
        assert!(!counted || !table.build.is_empty() && !table.day.is_empty());
    }

    #[test]
    fn what_is_said_is_what_was_counted() {
        let side = |civ, won, drawn, best| Side {
            civ,
            won,
            drawn,
            of: 12,
            best: Some(best),
        };
        let counted = Counted {
            needed: Some(32),
            sides: vec![side(1, 0, 0, 24), side(2, 0, 3, 20), side(3, 11, 0, 40)],
            ..Counted::default()
        };
        let named = |civ| (civ == 3).then(|| "Greeks".to_string());
        let card = |decides, person| counted.card(decides, person, named).unwrap();
        assert_eq!(card(Some(1), Some(1)), "No AI wins this yet");
        assert_eq!(card(Some(2), Some(2)), "Standard AI · draws 3 of 12");
        assert_eq!(card(Some(3), Some(3)), "Standard AI · wins 11 of 12");
        assert_eq!(card(Some(3), None), "Standard AI · wins 11 of 12");
        assert_eq!(card(None, Some(1)), "Standard AI · wins 11 of 12 as Greeks");
        // Where another side decides, its defeats are victories and its victories defeats.
        assert_eq!(
            card(Some(1), Some(3)),
            "Standard AI · wins 12 of 12 as Greeks"
        );
        assert_eq!(
            card(Some(2), Some(3)),
            "Standard AI · wins 9 of 12 as Greeks"
        );
        assert_eq!(card(Some(3), Some(1)), "Standard AI · wins 1 of 12");
        let all = Counted {
            sides: vec![side(2, 12, 0, 50)],
            ..counted.clone()
        };
        let card = all.card(Some(2), Some(3), named).unwrap();
        assert_eq!(card, "Standard AI · never wins as Greeks");
        // A side that was not counted has nothing to say.
        assert_eq!(counted.card(Some(5), Some(5), named), None);
        assert_eq!(counted.sentence(5, None), None);
        let said = |civ, decides| counted.sentence(civ, decides).unwrap();
        assert_eq!(
            said(3, None),
            "As a computer's side the standard AI wins 11 of 12 games with it"
        );
        assert_eq!(
            said(1, None),
            "As a computer's side the standard AI never wins with it: best 24 of 32 points"
        );
        // Another side's points decide, and none are said.
        assert_eq!(
            said(1, Some(3)),
            "As a computer's side the standard AI wins 1 of 12 games with it"
        );
        assert_eq!(
            all.sentence(5, Some(2)).unwrap(),
            "As a computer's side the standard AI never wins with it"
        );
        assert_eq!(
            said(2, Some(2)),
            "As a computer's side the standard AI never wins with it, and draws 3 of 12 games: best 20 of 32 points"
        );
        let footing = |difficulty| {
            let level = Counted {
                difficulty,
                ..Counted::default()
            };
            level.footing()
        };
        assert_eq!(
            footing(5),
            "A computer's side has advantages on Deity that yours has not: no upkeep, cheaper building."
        );
        assert!(footing(4).contains("Emperor") && footing(4).contains("cheaper"));
        assert!(footing(3).ends_with("on King that yours has not: no upkeep."));
        assert!(footing(2).contains("costs it more"));
        let share = |decides| counted.share(Some(decides), Some(decides));
        assert!(share(3) > share(2) && share(2) > share(1));
        assert!(counted.share(Some(1), Some(3)) > share(3));
    }
}
