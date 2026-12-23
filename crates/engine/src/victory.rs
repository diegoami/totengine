//! Ending a game without the spaceship: the original's final score (`0x486a80`), date limit
//! (`0x473e70`), destroyed-civ test (the head of `0x48bb52`) and civilization rating
//! (`0x42c848..0x42c91e`), ported as pure functions. `tools/victory_check.py` runs the original
//! routines on synthetic worlds; the tests replay its vectors. The spaceship terms are zero.

use tot_kit::Rules;

/// The score weights, the signed bytes `0x5f5ece..0x5f5ed5` (`@COSMIC` rows 22..29). The third
/// is the spaceship's and is not used here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Weights {
    pub citizen: i8,
    pub wonder: i8,
    pub spaceship: i8,
    pub pollution: i8,
    pub peace: i8,
    pub future: i8,
    pub betrayal: i8,
    pub casualty: i8,
}

impl Default for Weights {
    /// The values `0x412a3c` stores before the rules file is read.
    fn default() -> Self {
        Self::from_bytes([1, 20, 1, -10, 1, 5, 0, 0])
    }
}

impl Weights {
    fn from_bytes(w: [i8; 8]) -> Self {
        Self {
            citizen: w[0],
            wonder: w[1],
            spaceship: w[2],
            pollution: w[3],
            peace: w[4],
            future: w[5],
            betrayal: w[6],
            casualty: w[7],
        }
    }

    /// The rules file's weights; a missing or unreadable row keeps the default. The stored byte
    /// is the low byte of the number read.
    pub fn from_rules(rules: &Rules) -> Self {
        let rows = rules.section("COSMIC");
        let default = [1, 20, 1, -10, 1, 5, 0, 0];
        Self::from_bytes(std::array::from_fn(|k| {
            rows.and_then(|s| s.rows.get(22 + k))
                .and_then(|r| r.first())
                .and_then(|f| f.trim().parse::<i32>().ok())
                .map_or(default[k], |v| v as i8)
        }))
    }
}

/// One city slot as the score reads it: live dword `+0x56`, owner `+0x0a`, size `+0x0b`, happy
/// `+0x54`, unhappy `+0x55`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScoreCity {
    pub live: bool,
    pub owner: u8,
    pub size: i8,
    pub happy: i8,
    pub unhappy: i8,
}

/// Everything `0x486a80` reads for the civ `civ`.
#[derive(Clone, Debug)]
pub struct ScoreInputs {
    pub civ: u8,
    /// `0x607648`.
    pub turn: i16,
    /// `0x607664`.
    pub peace_turns: i16,
    /// `0x607640`: bits 4 and 8 scale the conquest bonus.
    pub flags: u16,
    /// `0x607638`: bit `0x100` floors the bonus turn at 250.
    pub options: u16,
    /// `0x607659`.
    pub barbarians: u8,
    /// `0x60765d`: opposing civs at the start.
    pub opponents: u8,
    /// `0x60765a`: civs in play, barbarians included.
    pub alive_mask: u8,
    /// Byte `0x5f68b9` of the civ.
    pub future: u8,
    /// Byte `0x5f68c6` of the civ.
    pub reputation: u8,
    /// Sum of the per-type kill counters `0x5f69d0` of the civ.
    pub kills: i32,
    pub weights: Weights,
    /// City slots in order; the wonders name them by index.
    pub cities: Vec<ScoreCity>,
    /// The 28 wonder slots `0x607736`: a city index, or negative.
    pub wonders: [i16; 28],
    /// Per map: polluted tiles `0x607794` and those counted in computer cities `0x60778c`.
    pub maps: Vec<(i16, i16)>,
}

/// The parts the score window shows, and the score.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub citizens: i32,
    pub achievements: i32,
    pub pollution: i32,
    pub peace: i32,
    pub future: i32,
    pub barbarians: i32,
    pub casualties: i32,
    pub betrayals: i32,
    /// The sum of the parts, floored at zero ("Total Score").
    pub total: i32,
    /// The conquest bonus, zero unless the civ is the only one left ("Bonus Score").
    pub bonus: i32,
}

impl Score {
    /// The final score: the larger of the bonus and the total, not their sum.
    pub fn final_score(&self) -> i32 {
        self.bonus.max(self.total)
    }

    /// Whether the window labels the final line "Bonus Score".
    pub fn is_bonus(&self) -> bool {
        self.bonus > self.total
    }
}

/// `0x486a80`, without the spaceship and without the scenario-objective path.
pub fn final_score(i: &ScoreInputs) -> Score {
    let w = i.weights;
    let own = |c: &&ScoreCity| c.live && c.owner == i.civ;
    let people: i32 = i
        .cities
        .iter()
        .filter(own)
        .map(|c| i32::from(c.size) + i32::from(c.happy) - i32::from(c.unhappy))
        .sum();
    // The wonder loop checks the city's owner only, not whether the slot is live.
    let wonders = i
        .wonders
        .iter()
        .filter(|&&slot| {
            usize::try_from(slot)
                .ok()
                .and_then(|s| i.cities.get(s))
                .is_some_and(|c| c.owner == i.civ)
        })
        .count() as i32;
    let polluted: i32 = i
        .maps
        .iter()
        .map(|&(p, c)| i32::from(p) - i32::from(c))
        .sum();
    let citizens = i32::from(w.citizen) * people;
    let achievements = i32::from(w.wonder) * wonders;
    let pollution = i32::from(w.pollution) * polluted;
    let peace = if i.turn >= 200 {
        i32::from(w.peace) * (3 * i32::from(i.peace_turns)).clamp(0, 100)
    } else {
        0
    };
    let future = i32::from(w.future) * i32::from(i.future);
    let barbarians = 25 * i32::from(i.barbarians) - 50;
    let casualties = i32::from(w.casualty) * i.kills;
    let betrayals = i32::from(w.betrayal) * i32::from(i.reputation);
    let total = (citizens
        + achievements
        + pollution
        + peace
        + future
        + barbarians
        + casualties
        + betrayals)
        .max(0);
    let only_civ_left = i.alive_mask & 0xfe == 1u8.checked_shl(i.civ.into()).unwrap_or(0);
    let bonus = if only_civ_left {
        let mut turn = i32::from(i.turn);
        if i.options & 0x100 != 0 {
            turn = turn.max(250);
        }
        let mut bonus = 100 * i32::from(i.opponents) + 2 * (570 - turn) + 400;
        if i.flags & 4 != 0 {
            bonus = bonus * 5 / 4;
        }
        if i.flags & 8 != 0 {
            bonus = bonus * 4 / 5;
        }
        bonus
    } else {
        0
    };
    Score {
        citizens,
        achievements,
        pollution,
        peace,
        future,
        barbarians,
        casualties,
        betrayals,
        total,
        bonus,
    }
}

/// What the date test does this round.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DateStep {
    Nothing,
    /// The scenario's limit is five turns away (`SCENARIOENDS`).
    ScenarioWarning,
    /// The scenario's limit is reached (`SCENARIOEND`): the game ends.
    ScenarioEnd,
    /// The year 2000 (`PLANRETIRE`).
    RetireWarning,
    /// The year 2020 (`DORETIRE`): the game ends.
    Retire,
}

impl DateStep {
    pub fn ends(self) -> bool {
        matches!(self, Self::ScenarioEnd | Self::Retire)
    }
}

/// `0x473e70`: `flags` is `0x607640`, `reason` `0x5f46f4`, `limit` the scenario turn limit
/// `0x5f5ea8` (zero: none). On an end the original also sets bit 2 of `flags` and reason 5.
pub fn date_step(flags: u16, reason: u32, limit: i16, turn: i16, year: i16) -> DateStep {
    if flags & 2 != 0 || reason != 0 {
        return DateStep::Nothing;
    }
    if flags & 0x80 != 0 && limit != 0 {
        return if i32::from(turn) == i32::from(limit) - 5 {
            DateStep::ScenarioWarning
        } else if turn == limit {
            DateStep::ScenarioEnd
        } else {
            DateStep::Nothing
        };
    }
    match year {
        2000 => DateStep::RetireWarning,
        2020 => DateStep::Retire,
        _ => DateStep::Nothing,
    }
}

/// The test at the head of `0x48bb52`: civ 0, the owner of a live city and the owner of a live
/// settler (role 5) are not destroyed. `cities` are `(live, owner)`, `units`
/// `(live, owner, role)`.
pub fn civ_destroyed(
    civ: u8,
    cities: impl IntoIterator<Item = (bool, u8)>,
    units: impl IntoIterator<Item = (bool, u8, u8)>,
) -> bool {
    civ != 0
        && !cities.into_iter().any(|(live, owner)| live && owner == civ)
        && !units
            .into_iter()
            .any(|(live, owner, role)| live && owner == civ && role == 5)
}

/// The rating window: `(rating in percent, title index)`. The index picks a line of the
/// `@MALEFAME` or `@FEMALEFAME` list.
pub fn rating(difficulty: u8, score: &Score) -> (i32, u8) {
    const FACTOR: [i32; 6] = [4, 5, 6, 8, 10, 13];
    let rating = FACTOR[usize::from(difficulty).min(5)] * score.final_score() / 100;
    let steps = (1..=24i32).rev().find(|i| i * i / 3 <= rating).unwrap_or(1);
    (rating, (steps - 1) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    const VECTORS: &str = include_str!("../../../docs/evidence/victory-vectors.txt");

    fn cases(kind: &str) -> Vec<Vec<&'static str>> {
        let found: Vec<Vec<&str>> = VECTORS
            .lines()
            .filter_map(|l| l.strip_prefix(kind)?.strip_prefix(' '))
            .map(|l| l.split(' ').collect())
            .collect();
        assert!(found.len() >= 500, "{kind}: {} cases", found.len());
        found
    }

    fn num<T: std::str::FromStr>(s: &str) -> T
    where
        T::Err: std::fmt::Debug,
    {
        s.parse().unwrap()
    }

    fn nums<T: std::str::FromStr>(s: &str) -> Vec<T>
    where
        T::Err: std::fmt::Debug,
    {
        s.split(',').map(num).collect()
    }

    fn list<T: std::str::FromStr>(s: &str) -> Vec<Vec<T>>
    where
        T::Err: std::fmt::Debug,
    {
        if s == "-" {
            Vec::new()
        } else {
            s.split('+').map(nums).collect()
        }
    }

    #[test]
    fn native_victory_scores() {
        for f in cases("score") {
            let w: Vec<i8> = nums(f[12]);
            let inputs = ScoreInputs {
                civ: num(f[0]),
                turn: num(f[1]),
                peace_turns: num(f[2]),
                flags: num(f[3]),
                options: num(f[4]),
                barbarians: num(f[6]),
                opponents: num(f[7]),
                alive_mask: num(f[8]),
                future: num(f[9]),
                reputation: num(f[10]),
                kills: num(f[11]),
                weights: Weights::from_bytes(w.try_into().unwrap()),
                cities: list::<i16>(f[13])
                    .iter()
                    .map(|c| ScoreCity {
                        live: c[0] != 0,
                        owner: c[1] as u8,
                        size: c[2] as i8,
                        happy: c[3] as i8,
                        unhappy: c[4] as i8,
                    })
                    .collect(),
                wonders: nums::<i16>(f[14]).try_into().unwrap(),
                maps: list::<i16>(f[15]).iter().map(|m| (m[0], m[1])).collect(),
            };
            let s = final_score(&inputs);
            let parts = [
                s.citizens,
                s.achievements,
                s.pollution,
                s.peace,
                s.future,
                s.barbarians,
                s.casualties,
                s.betrayals,
                s.total,
                s.bonus,
            ];
            assert_eq!(parts.to_vec(), nums::<i32>(f[16]), "{f:?}");
        }
    }

    #[test]
    fn native_victory_dates() {
        for f in cases("date") {
            let (flags, reason): (u16, u32) = (num(f[0]), num(f[1]));
            let step = date_step(flags, reason, num(f[2]), num(f[3]), num(f[4]));
            let expected = match f[8] {
                "-" => DateStep::Nothing,
                "SCENARIOENDS" => DateStep::ScenarioWarning,
                "SCENARIOEND" => DateStep::ScenarioEnd,
                "PLANRETIRE" => DateStep::RetireWarning,
                "DORETIRE" => DateStep::Retire,
                other => panic!("box {other}"),
            };
            assert_eq!(step, expected, "{f:?}");
            let after = (num::<u16>(f[6]), num::<u32>(f[7]));
            let want = if step.ends() {
                (flags | 2, 5)
            } else {
                (flags, reason)
            };
            assert_eq!(after, want, "{f:?}");
        }
    }

    #[test]
    fn native_victory_destroyed_civs() {
        for f in cases("destroy") {
            let roles: Vec<u8> = nums(f[2]);
            let destroyed = civ_destroyed(
                num(f[0]),
                list::<u8>(f[1]).iter().map(|c| (c[0] != 0, c[1])),
                list::<u8>(f[3])
                    .iter()
                    .map(|u| (u[0] != 0, u[1], roles[usize::from(u[2])])),
            );
            assert_eq!(destroyed, f[4] == "1", "{f:?}");
        }
    }

    #[test]
    fn native_victory_ratings() {
        for f in cases("rating") {
            let score = Score {
                bonus: num(f[1]),
                total: num(f[2]),
                ..Score::default()
            };
            let got = rating(num(f[0]), &score);
            assert_eq!(got, (num(f[3]), num(f[4])), "{f:?}");
        }
    }

    #[test]
    fn victory_weights_come_from_the_rules() {
        let mut text = String::from("@COSMIC\n");
        for v in [0; 22].into_iter().chain([2, 30, 3, -7, 4, 6, -1, 9]) {
            text.push_str(&format!("{v}\n"));
        }
        let rules = tot_kit::parse_rules(&text);
        assert_eq!(
            Weights::from_rules(&rules),
            Weights::from_bytes([2, 30, 3, -7, 4, 6, -1, 9])
        );
        assert_eq!(
            Weights::from_rules(&tot_kit::parse_rules("")),
            Weights::default()
        );
    }

    #[test]
    fn victory_the_bonus_line_needs_a_larger_bonus() {
        let score = |bonus, total| Score {
            bonus,
            total,
            ..Score::default()
        };
        assert!(score(2, 1).is_bonus());
        assert!(!score(1, 1).is_bonus());
    }
}
