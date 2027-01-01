//! The table of how the original's AI fares in the scenarios when it plays every side (`docs/play/standard.json`): what the
//! start screen and a scenario's page say where no program of ours is a partner. Without a count nothing is said.

use crate::programs::Which;
use serde::Deserialize;
#[cfg(not(test))]
use std::sync::OnceLock;

#[cfg(not(test))]
const TABLE: &str = include_str!("../../../docs/play/standard.json");

/// The games of one side.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Side {
    pub civ: u8,
    /// By the verdict for this side.
    pub won: u32,
    #[serde(default)]
    pub drawn: u32,
    pub of: u32,
    /// The most points it had at the end, where points decide.
    #[serde(default)]
    pub best: Option<i32>,
    /// The mean, if it is known, the fewest and the most; only where its own points decide.
    #[serde(default)]
    pub points: Option<[Option<f64>; 3]>,
    /// How many at the beginning, and at the end in the mean.
    #[serde(default)]
    pub cities: Option<[f64; 2]>,
    /// Its mean place by score among the sides that began.
    #[serde(default)]
    pub place: Option<f64>,
    /// What the same side won, and of how many games, where its seat only ended its turns.
    #[serde(default)]
    pub idle: Option<[u32; 2]>,
    /// In so many of the games it was wiped out.
    #[serde(default)]
    pub gone: u32,
}

impl Side {
    /// Better is more won, then more drawn, then more points.
    fn worth(&self) -> (u32, u32, i32) {
        let part = |n: u32| n * 1000 / self.of.max(1);
        (part(self.won), part(self.drawn), self.most().unwrap_or(0))
    }

    pub fn most(&self) -> Option<i32> {
        let most = self.points.and_then(|p| p[2]).map(|n| n as i32);
        most.or(self.best)
    }
}

/// Whose seat the AI led in these games.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Chair {
    #[default]
    Computer,
    /// A person's, which has none of a computer's advantages.
    Person,
}

/// The games of a scenario on one level, in one seat.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Counted {
    /// As the installation has it: `FallRome/ROMFALL.scn`.
    pub scenario: String,
    /// What it is, in a folder of any name ([`Which`]).
    #[serde(default, deserialize_with = "crate::programs::hex")]
    pub mark: Option<u64>,
    /// The points of a marginal victory; none where no points decide.
    #[serde(default)]
    pub needed: Option<i32>,
    /// The side whose points decide for all, where that is so.
    #[serde(default)]
    pub decides: Option<u8>,
    pub difficulty: u8,
    pub barbarians: u8,
    #[serde(default)]
    pub seat: Chair,
    /// Of these games; else of the whole table.
    #[serde(default)]
    pub build: Option<String>,
    #[serde(default)]
    pub day: Option<String>,
    #[serde(default)]
    pub seeds: Option<String>,
    /// How many sides there were, where not all of them stand here.
    #[serde(default)]
    pub of_sides: Option<usize>,
    /// Why it could not be played.
    #[serde(default)]
    pub fault: Option<String>,
    pub sides: Vec<Side>,
}

/// All of them, and under which conditions they were played.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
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

/// All entries of a scenario, as they stand in the file.
fn rows<'a>(which: impl Into<Which<'a>>) -> Vec<&'static Counted> {
    let all: &'static [Counted] = &table().scenarios;
    which.into().rows(all, |c| (&c.scenario, c.mark))
}

/// The newest count of all sides of a scenario, each led as a computer's.
pub fn of<'a>(which: impl Into<Which<'a>>) -> Option<&'static Counted> {
    let mut all = rows(which).into_iter();
    all.rfind(|c| c.seat == Chair::Computer && !c.sides.is_empty())
}

/// What is known of one side, and from which games.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub counted: &'static Counted,
    pub side: Side,
}

/// The games of a side: in the person's seat before a computer's, then on this level, then the most of them, then the newest.
pub fn side_of<'a>(
    which: impl Into<Which<'a>>,
    civ: u8,
    decides: Option<u8>,
    level: Option<u8>,
) -> Option<Found> {
    let found = rows(which)
        .into_iter()
        .enumerate()
        .filter_map(|(n, counted)| {
            let side = counted.ended(civ, decides)?;
            let rank = (counted.seat, Some(counted.difficulty) == level, side.of, n);
            Some((rank, Found { counted, side }))
        });
    found.max_by_key(|f| f.0).map(|f| f.1)
}

/// Why a scenario could not be played by the AI, where it was tried and nothing else is known.
pub fn fault<'a>(which: impl Into<Which<'a>>) -> Option<&'static str> {
    let all = rows(which);
    match all.iter().any(|c| !c.sides.is_empty()) {
        true => None,
        false => all.iter().rev().find_map(|c| c.fault.as_deref()),
    }
}

/// The side of which a card speaks: `person`, which is meant to be played, where one side's objectives decide for all or where it
/// was played in the person's seat; else, where each is judged by its own, the best one.
pub fn judged<'a>(
    which: impl Into<Which<'a>>,
    decides: Option<u8>,
    person: Option<u8>,
) -> Option<Found> {
    let which = which.into();
    if let Some(deciding) = decides {
        return side_of(which, person.unwrap_or(deciding), decides, None);
    }
    let meant = person.and_then(|civ| side_of(which, civ, None, None));
    if let Some(found) = meant.filter(|f| f.counted.seat == Chair::Person) {
        return Some(found);
    }
    (1..8u8)
        .filter_map(|civ| side_of(which, civ, None, None))
        .max_by_key(|f| (f.side.worth(), std::cmp::Reverse(f.side.civ)))
}

/// "1 draw", "2 draws".
fn some(n: u32, one: &str, many: &str) -> Option<String> {
    match n {
        0 => None,
        1 => Some(format!("1 {one}")),
        n => Some(format!("{n} {many}")),
    }
}

fn ordinal(n: u32) -> String {
    let end = match (n % 10, n % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{n}{end}")
}

impl Found {
    fn lost(&self) -> u32 {
        let s = &self.side;
        s.of.saturating_sub(s.won + s.drawn)
    }

    /// The points of a victory, where this side's decide.
    fn needed(&self) -> Option<i32> {
        let its = self.counted.decides.is_none_or(|d| d == self.side.civ);
        self.counted.needed.filter(|n| its && *n > 0)
    }

    fn as_often_idle(&self) -> bool {
        crate::programs::as_often_idle(self.side.won, self.side.of, self.side.idle)
    }

    /// It was wiped out in every game.
    fn gone(&self) -> bool {
        self.side.of > 0 && self.side.gone >= self.side.of
    }

    /// "13 to 15 of 24 points", where its own points decide.
    fn points(&self) -> Option<String> {
        let needed = self.needed()?;
        Some(match (self.side.points, self.side.best) {
            (Some([_, Some(least), Some(most)]), _) if least == most => {
                format!("{most:.0} of {needed} points")
            }
            (Some([_, Some(least), Some(most)]), _) => {
                format!("{least:.0} to {most:.0} of {needed} points")
            }
            (_, Some(best)) => format!("best {best} of {needed} points"),
            _ => return None,
        })
    }

    /// "2nd of 7", where no points decide.
    fn place(&self) -> Option<String> {
        let place = self.side.place.filter(|_| self.counted.needed.is_none())?;
        let sides = (self.counted.of_sides).unwrap_or(self.counted.sides.len());
        Some(format!("{} of {sides}", ordinal(place.round() as u32)))
    }

    fn cities(&self) -> Option<String> {
        let [_, end] = self.side.cities?;
        some(end.round() as u32, "city", "cities").or(Some("no city".into()))
    }

    /// The result in a few words: "wins 3 of 8", "13 to 15 of 24 points · draw", "ends 2nd of 7 · 9 cities".
    fn result(&self) -> String {
        if self.gone() {
            return "wiped out".into();
        }
        if let Some(place) = self.place() {
            let cities = self
                .cities()
                .map_or_else(String::new, |c| format!(" · {c}"));
            return format!("ends {place}{cities}");
        }
        let s = &self.side;
        let verdict = match (s.won, s.drawn, self.lost()) {
            (1.., ..) => {
                let idle = if self.as_often_idle() {
                    ", also without an order"
                } else {
                    ""
                };
                return format!("wins {} of {}{idle}", s.won, s.of);
            }
            (_, 1.., 0) => "draw".to_string(),
            (_, 1.., lost) => {
                let parts = [
                    some(s.drawn, "draw", "draws"),
                    some(lost, "defeat", "defeats"),
                ];
                parts.into_iter().flatten().collect::<Vec<_>>().join(", ")
            }
            _ => "defeat".into(),
        };
        match self.points() {
            Some(points) => format!("{points} · {verdict}"),
            None => verdict,
        }
    }

    /// The line of a card, the longest first: with the side's name, where it is not the one that is played and decides as well,
    /// without it, and the result alone.
    pub fn card(&self, decides: Option<u8>, named: impl Fn(u8) -> Option<String>) -> [String; 3] {
        let civ = self.side.civ;
        let whose = named(civ).filter(|_| decides != Some(civ));
        let whose = whose.map_or_else(String::new, |n| format!(" as {n}"));
        let result = self.result();
        let mut letters = result.chars();
        let first = letters.next().into_iter().flat_map(char::to_uppercase);
        [
            format!("Standard AI{whose}: {result}"),
            format!("Standard AI: {result}"),
            first.chain(letters).collect(),
        ]
    }

    /// By what the scenarios are sorted: the share of games that it won, then drew, then of the points needed.
    pub fn share(&self) -> (u32, u32, u32) {
        let worth = self.side.worth();
        let points = self.needed().map_or(0, |needed| {
            self.side.most().unwrap_or(0).max(0) * 1000 / needed
        });
        (worth.0, worth.1, points as u32)
    }

    /// How it fares beside a person. A computer's side has advantages, so a figure of one says that it is one.
    pub fn beside(&self) -> String {
        let s = &self.side;
        let level = crate::programs::level(self.counted.difficulty);
        let games = some(s.of, "game", "games").unwrap_or_default();
        let did = match self.place() {
            _ if self.gone() => format!("wiped out in {games}"),
            Some(place) => {
                let cities = self
                    .cities()
                    .map_or_else(String::new, |c| format!(" with {c}"));
                format!("it ends {place}{cities} ({games})")
            }
            None => {
                let parts = [
                    some(s.won, "victory", "victories"),
                    some(s.drawn, "draw", "draws"),
                    some(self.lost(), "defeat", "defeats"),
                ];
                let parts: Vec<String> = parts.into_iter().flatten().collect();
                let points = self.points().map_or_else(String::new, |p| format!(", {p}"));
                format!("{} in {games}{points}", parts.join(", "))
            }
        };
        let did = match self.as_often_idle() {
            true => format!("{did}; it wins as often without an order"),
            false => did,
        };
        match self.counted.seat {
            Chair::Person => format!("In your seat on {level}: {did}"),
            Chair::Computer => format!(
                "As a computer's side on {level}: {did}; in your seat, without a computer's advantages, nobody has counted"
            ),
        }
    }
}

impl Counted {
    pub fn side(&self, civ: u8) -> Option<&Side> {
        self.sides.iter().find(|s| s.civ == civ && s.of > 0)
    }

    /// How the games ended for a civilization. Where another one's objectives decide and only that one was written down, its
    /// defeats are this one's victories and the other way round, as the engine's verdict has it
    /// (`engine::victory::objective_verdict`).
    pub fn ended(&self, civ: u8, decides: Option<u8>) -> Option<Side> {
        if let Some(own) = self.side(civ) {
            return Some(own.clone());
        }
        let other = self.side(decides.filter(|&d| d != civ)?)?;
        Some(Side {
            civ,
            won: other.of.saturating_sub(other.won + other.drawn),
            drawn: other.drawn,
            of: other.of,
            // The points are the other's.
            ..Side::default()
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
            assert!(!c.sides.is_empty() || c.fault.is_some(), "{}", c.scenario);
            for s in &c.sides {
                assert!((1..8).contains(&s.civ) && s.won + s.drawn <= s.of);
                if let Some([mean, Some(least), Some(most)]) = s.points {
                    assert!(least <= most && mean.is_none_or(|m| least <= m && m <= most));
                }
            }
        }
        let counted = !table.scenarios.is_empty();
        assert!(!counted || !table.build.is_empty() && !table.day.is_empty());
    }

    const OWN: &str = "Scenario/Own/Own.scn";

    /// Entries for one scenario, each `"seat":…, "difficulty":…, …, "sides":[…]`.
    fn given(entries: &[&str]) {
        let all = entries.iter();
        let all: Vec<String> = all
            .map(|e| format!(r#"{{"scenario":"{OWN}","barbarians":1,{e}}}"#))
            .collect();
        made_up(&format!(
            r#"{{"build":"b","day":"d","against":"a","scenarios":[{}]}}"#,
            all.join(",")
        ));
    }

    fn named(civ: u8) -> Option<String> {
        (civ == 3).then(|| "Greeks".to_string())
    }

    #[test]
    fn a_card_has_a_result() {
        given(&[
            r#""needed":32,"difficulty":5,"sides":[{"civ":1,"won":0,"of":12,"best":24},
            {"civ":2,"won":0,"drawn":3,"of":12,"best":20},{"civ":3,"won":11,"of":12,"best":40}]"#,
        ]);
        let card = |decides, person: u8| {
            judged(OWN, decides, Some(person))
                .unwrap()
                .card(decides, named)
        };
        assert_eq!(
            card(Some(1), 1)[0],
            "Standard AI: best 24 of 32 points · defeat"
        );
        assert_eq!(
            card(Some(2), 2)[0],
            "Standard AI: best 20 of 32 points · 3 draws, 9 defeats"
        );
        assert_eq!(card(Some(3), 3)[0], "Standard AI: wins 11 of 12");
        // Where each is judged by its own it is the best one.
        let best = card(None, 1);
        assert_eq!(best[0], "Standard AI as Greeks: wins 11 of 12");
        assert_eq!(best[1..], ["Standard AI: wins 11 of 12", "Wins 11 of 12"]);
        // A side with no entry of its own has the other one's defeats as victories.
        let other = judged(OWN, Some(1), Some(6)).unwrap();
        assert_eq!(
            (other.side.won, other.side.drawn, other.side.best),
            (12, 0, None)
        );
        assert_eq!(judged(OWN, Some(5), Some(6)), None);
        let share = |civ| judged(OWN, Some(civ), Some(civ)).unwrap().share();
        assert_eq!(share(1), (0, 0, 750));
        assert!(share(3) > share(2) && share(2) > share(1));
    }

    #[test]
    fn the_persons_seat_comes_first_then_the_level_then_the_newest() {
        given(&[
            r#""needed":24,"difficulty":5,"sides":[{"civ":1,"won":3,"of":12}]"#,
            r#""needed":24,"difficulty":2,"sides":[{"civ":1,"won":1,"of":12},{"civ":2,"won":7,"of":12}]"#,
            r#""needed":24,"difficulty":5,"sides":[{"civ":1,"won":2,"of":12}]"#,
            r#""needed":24,"difficulty":2,"seat":"person","sides":[{"civ":1,"won":0,"drawn":8,"of":8,"points":[14.1,13,15]}]"#,
        ]);
        let of = |civ, level| side_of(OWN, civ, None, level).unwrap();
        assert_eq!(
            of(1, Some(5)).beside(),
            "In your seat on Prince: 8 draws in 8 games, 13 to 15 of 24 points"
        );
        assert!(of(2, Some(5)).beside().starts_with(
            "As a computer's side on Prince: 7 victories, 5 defeats in 12 games; in your seat,"
        ));
        let card = judged(OWN, None, Some(1)).unwrap().card(None, named);
        assert_eq!(card[0], "Standard AI: 13 to 15 of 24 points · draw");
        // The side that is meant was not led in a person's seat: the best one of all.
        assert_eq!(judged(OWN, None, Some(3)).unwrap().side.civ, 2);
        assert_eq!(
            super::of(OWN).unwrap().sides[0].won,
            2,
            "the newest count of all sides"
        );
        given(&[
            r#""needed":24,"difficulty":5,"sides":[{"civ":1,"won":3,"of":12}]"#,
            r#""needed":24,"difficulty":2,"sides":[{"civ":1,"won":1,"of":12}]"#,
            r#""needed":24,"difficulty":5,"sides":[{"civ":1,"won":2,"of":12}]"#,
        ]);
        assert_eq!(of(1, Some(5)).side.won, 2);
        assert_eq!(of(1, Some(2)).side.won, 1);
        assert_eq!(of(1, None).side.won, 2);
    }

    #[test]
    fn where_no_points_decide_it_has_a_place() {
        given(&[
            r#""difficulty":2,"sides":[{"civ":1,"won":0,"of":4,"cities":[12,9.4],"place":2.3},{"civ":2,"won":0,"of":4,"cities":[1,1],"place":1}]"#,
            r#""difficulty":2,"seat":"person","of_sides":7,"sides":[{"civ":1,"won":0,"of":4,"cities":[12,0],"place":6.6}]"#,
        ]);
        let person = judged(OWN, None, Some(1)).unwrap();
        assert_eq!(person.card(None, named)[2], "Ends 7th of 7 · no city");
        assert_eq!(
            person.beside(),
            "In your seat on Prince: it ends 7th of 7 with no city (4 games)"
        );
        // Wiped out in all of them: that is the result.
        given(&[
            r#""difficulty":2,"seat":"person","of_sides":7,"sides":[{"civ":1,"won":0,"of":1,"cities":[12,0],"place":7,"gone":1}]"#,
            r#""difficulty":2,"sides":[{"civ":1,"won":0,"of":4,"cities":[12,9.4],"place":2.3},{"civ":2,"won":0,"of":4,"cities":[1,1],"place":1}]"#,
        ]);
        let gone = side_of(OWN, 1, None, None).unwrap();
        assert_eq!(gone.card(None, named)[1], "Standard AI: wiped out");
        assert_eq!(gone.beside(), "In your seat on Prince: wiped out in 1 game");
        let other = side_of(OWN, 2, None, None).unwrap();
        assert_eq!(
            other.card(None, named)[0],
            "Standard AI: ends 1st of 2 · 1 city"
        );
        // Of several sides in the person's seat each is found by itself, and who wins as often without an order says so.
        given(&[
            r#""needed":9,"difficulty":2,"seat":"person","of_sides":7,"sides":[{"civ":1,"won":4,"of":8,"idle":[3,8]},{"civ":4,"won":8,"of":8,"idle":[5,8]}]"#,
        ]);
        let of = |civ| side_of(OWN, civ, None, None).unwrap();
        assert_eq!(
            of(1).card(None, named)[1],
            "Standard AI: wins 4 of 8, also without an order"
        );
        assert!(of(1)
            .beside()
            .ends_with("4 defeats in 8 games; it wins as often without an order"));
        assert_eq!(of(4).card(None, named)[1], "Standard AI: wins 8 of 8");
        let all: Vec<String> = [1, 2, 3, 4, 11, 12, 13, 21, 22].map(ordinal).into();
        assert_eq!(all.join(" "), "1st 2nd 3rd 4th 11th 12th 13th 21st 22nd");
    }

    /// One new game is no better than eight older ones, and points of a side that does not decide are not held against the
    /// points that are needed.
    #[test]
    fn more_games_count_more_and_only_deciding_points_are_said() {
        given(&[
            r#""needed":12,"decides":5,"difficulty":2,"seat":"person","sides":[{"civ":1,"won":0,"drawn":2,"of":8,"points":[1,1,4]}]"#,
            r#""needed":12,"decides":5,"difficulty":2,"seat":"person","sides":[{"civ":1,"won":1,"of":1,"points":[1,1,1]}]"#,
        ]);
        let found = judged(OWN, Some(5), Some(1)).unwrap();
        assert_eq!(found.side.of, 8);
        assert_eq!(
            found.card(Some(5), named)[1],
            "Standard AI: 2 draws, 6 defeats"
        );
        assert_eq!(
            found.beside(),
            "In your seat on Prince: 2 draws, 6 defeats in 8 games"
        );
        assert_eq!(found.share(), (0, 250, 0));
        // An entry of its own is as it stands, though another side decides; and where points decide no place is said.
        given(&[
            r#""needed":12,"decides":5,"difficulty":2,"sides":[{"civ":1,"won":3,"of":4,"place":6},{"civ":5,"won":0,"of":4,"points":[2,1,3],"place":2}]"#,
        ]);
        let of = |civ| {
            side_of(OWN, civ, Some(5), None)
                .unwrap()
                .card(Some(5), named)[1]
                .clone()
        };
        assert_eq!(of(1), "Standard AI: wins 3 of 4");
        assert_eq!(of(5), "Standard AI: 1 to 3 of 12 points · defeat");
    }

    #[test]
    fn what_could_not_be_played_says_why_as_long_as_nothing_else_is_known() {
        let broken = r#""difficulty":2,"fault":"It stops in the first turn.","sides":[]"#;
        given(&[broken]);
        assert_eq!(fault(OWN), Some("It stops in the first turn."));
        assert!(of(OWN).is_none() && judged(OWN, None, Some(1)).is_none());
        given(&[
            broken,
            r#""difficulty":5,"sides":[{"civ":1,"won":3,"of":12}]"#,
        ]);
        assert_eq!(fault(OWN), None);
    }

    #[test]
    fn a_computers_side_has_advantages() {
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
    }
}
