//! Original turn-to-year conversion (`0x46da89`), including scenario dates.
//! Native comparisons and the decoded table: `tools/calendar_check.py`.
//! [`date_text`] is the original's date formatter (`0x46dca5`).
use tot_kit::{CalendarSettings, Labels, MONTH_LABEL};

// (base year, span in turns, years per turn), original 0x5d4fa8.
const TABLE: [[(i32, i32, i32); 6]; 4] = [
    [
        (-4000, 250, 20),
        (1000, 50, 10),
        (1500, 50, 5),
        (1750, 50, 2),
        (1850, 50, 1),
        (1900, 100, 1),
    ],
    [
        (-4000, 60, 50),
        (-1000, 40, 25),
        (0, 150, 10),
        (1500, 50, 5),
        (1750, 50, 2),
        (1850, 50, 1),
    ],
    [
        (-4000, 60, 50),
        (-1000, 40, 25),
        (0, 50, 20),
        (1000, 50, 10),
        (1500, 50, 5),
        (1750, 50, 2),
    ],
    [
        (-4000, 60, 50),
        (-1000, 40, 25),
        (0, 75, 20),
        (1500, 25, 10),
        (1750, 50, 2),
        (1850, 50, 1),
    ],
];

/// What the briefing prints as the end of a scenario without a limit.
const BRIEFING_WITHOUT_LIMIT: i32 = 2000;

/// How a date number reads (`0x46dca5`): scenario flag 0x80 with a negative
/// calendar increment counts months, everything else counts years.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DateStyle {
    Years,
    Months,
}

impl DateStyle {
    /// The style for these settings; `None` when the date cannot be read
    /// (a scenario whose calendar parameters are not located, 0x33 files).
    pub fn of(flags: u16, settings: Option<CalendarSettings>) -> Option<Self> {
        if flags & 0x80 == 0 {
            return Some(Self::Years);
        }
        let settings = settings?;
        Some(if settings.increment < 0 {
            Self::Months
        } else {
            Self::Years
        })
    }
}

/// English label fallbacks: the standard `Labels.txt` values.
const ERA: [&str; 2] = ["B.C.", "A.D."];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "June", "July", "Aug", "Sept", "Oct", "Nov", "Dec",
];

/// The date as the original writes it (`0x46dca5`, English layout:
/// language preference 0 at `0x5d158c`).
///
/// - Months: label `420 + month` and the year, `"Dec 429"`. For a positive
///   date the month is `date % 12`; otherwise it is `11 + date % 12`
///   (truncating remainder), and the year is `|date / 12|` with no era.
/// - Years: `"A.D. 1500"` for a date >= 0, `"4000 B.C."` below zero
///   (labels 1 and 0).
///
/// `labels` is the `Labels.txt` in effect; a missing label falls back to
/// the standard English text.
pub fn date_text(date: i32, style: DateStyle, labels: Option<&Labels>) -> String {
    let label = |i: usize, fallback: &str| -> String {
        labels
            .and_then(|l| l.get(i))
            .unwrap_or(fallback)
            .to_string()
    };
    match style {
        DateStyle::Months => {
            let month = if date > 0 { date % 12 } else { 11 + date % 12 } as usize;
            format!(
                "{} {}",
                label(MONTH_LABEL + month, MONTHS[month]),
                (date / 12).unsigned_abs()
            )
        }
        DateStyle::Years if date >= 0 => format!("{} {date}", label(1, ERA[1])),
        DateStyle::Years => format!("{} {}", date.unsigned_abs(), label(0, ERA[0])),
    }
}

impl crate::WorldState {
    /// The current date and how it reads; `None` when the scenario's
    /// calendar is not located. The number is recomputed from the turn: the
    /// original's display ignored an edited year field (evidence README
    /// §T1-8 save writer).
    pub fn date(&self) -> Option<(i32, DateStyle)> {
        let flags = self.research_settings.flags;
        let style = DateStyle::of(flags, self.calendar)?;
        let settings = self.calendar?;
        Some((year(self.turn, self.difficulty, flags, settings), style))
    }

    /// The turn whose arrival ends the scenario (`0x473e70`): the editor's Maximum Turns, the
    /// last turn anyone plays being the one before it. `None` for an ordinary game, a scenario
    /// without a limit, and one whose parameters are not located; the original then goes by the
    /// years 2000 and 2020.
    pub fn scenario_limit(&self) -> Option<i16> {
        self.calendar
            .filter(|_| self.research_settings.flags & 0x80 != 0)
            .map(|c| c.maximum_turns)
            .filter(|&turn| turn != 0)
    }

    /// The end of the span in a scenario's briefing (`0x4183e8`, `0x41caad`, `0x4377f4`,
    /// `0x4fadc2`): the date of [`Self::scenario_limit`], or the number 2000 without one.
    pub fn briefing_end(&self) -> Option<(i32, DateStyle)> {
        let flags = self.research_settings.flags;
        let style = DateStyle::of(flags, self.calendar)?;
        let settings = self.calendar?;
        let end = self
            .scenario_limit()
            .map_or(BRIEFING_WITHOUT_LIMIT, |turn| {
                year(turn, self.difficulty, flags, settings)
            });
        Some((end, style))
    }
}

pub fn year(turn: i16, difficulty: u8, flags: u16, settings: CalendarSettings) -> i32 {
    let mut turn = turn as i32;
    let mut elapsed = 0;
    if settings.launch_turn >= 0 {
        elapsed = (turn - settings.launch_turn as i32).max(0);
        turn -= elapsed;
    }
    if flags & 128 != 0 && settings.increment != 0 && settings.start_year != 0 {
        return turn * (settings.increment as i32).abs() + settings.start_year as i32 - 1 + elapsed;
    }
    let adjusted = difficulty as i32 - i32::from(flags & 4 != 0) + i32::from(flags & 8 != 0);
    let row = &TABLE[(adjusted - 1).clamp(0, 3) as usize];
    if turn != 0 {
        turn -= 1;
    }
    for &(base, span, step) in row {
        if turn <= span {
            let year = base + step * turn;
            return if year == 0 {
                1 + elapsed
            } else {
                year + elapsed
            };
        }
        turn -= span;
    }
    let (base, span, step) = row[5];
    let year = base + span * step + turn;
    if year == 0 {
        1 + elapsed
    } else {
        year + elapsed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dates_read_like_the_original() {
        let y = DateStyle::Years;
        assert_eq!(date_text(-4000, y, None), "4000 B.C.");
        assert_eq!(date_text(1500, y, None), "A.D. 1500");
        assert_eq!(date_text(0, y, None), "A.D. 0");
        let m = DateStyle::Months;
        // FallRome turn 0: raw 5159 is December 429 (owner-observed "Dec 429").
        assert_eq!(date_text(5159, m, None), "Dec 429");
        assert_eq!(date_text(5160, m, None), "Jan 430");
        assert_eq!(date_text(12, m, None), "Jan 1");
        // Zero and below take the second branch: 11 + remainder.
        assert_eq!(date_text(0, m, None), "Dec 0");
        assert_eq!(date_text(-1, m, None), "Nov 0");
        assert_eq!(date_text(-13, m, None), "Nov 1");
        let fantasy = Labels::parse("@LABELS\n2\nFirst Age\nSecond Age \n").unwrap();
        assert_eq!(date_text(-10, y, Some(&fantasy)), "10 First Age");
        assert_eq!(date_text(10, y, Some(&fantasy)), "Second Age 10");
        // Short files fall back to the English month.
        assert_eq!(date_text(5159, m, Some(&fantasy)), "Dec 429");
    }

    #[test]
    fn style_follows_the_scenario_flag_and_increment() {
        let s = |increment| {
            Some(CalendarSettings {
                increment,
                start_year: 5160,
                ..CalendarSettings::default()
            })
        };
        assert_eq!(DateStyle::of(0, None), Some(DateStyle::Years));
        assert_eq!(DateStyle::of(0, s(-1)), Some(DateStyle::Years));
        assert_eq!(DateStyle::of(0x80, s(-5)), Some(DateStyle::Months));
        assert_eq!(DateStyle::of(0x80, s(10)), Some(DateStyle::Years));
        assert_eq!(DateStyle::of(0x80, None), None);
    }

    #[test]
    fn original_calendar_vectors() {
        let mut count = 0;
        for line in include_str!("../../../docs/evidence/calendar-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let v: Vec<i32> = line
                .split_whitespace()
                .map(|s| s.parse().unwrap())
                .collect();
            assert_eq!(
                year(
                    v[0] as i16,
                    v[1] as u8,
                    v[2] as u16,
                    CalendarSettings {
                        launch_turn: v[3] as i16,
                        increment: v[4] as i16,
                        start_year: v[5] as i16,
                        ..CalendarSettings::default()
                    }
                ),
                v[6],
                "{line}"
            );
            count += 1;
        }
        assert_eq!(count, 324);
    }

    /// Every line of `tools/scenario_deadline_check.py`: which of the two words the original
    /// takes for the scenario's limit, for the end its briefing prints and for its last turn.
    #[test]
    fn native_scenario_deadline_vectors() {
        let mut ends = std::collections::BTreeMap::new();
        for line in include_str!("../../../docs/evidence/scenario-deadline-vectors.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
        {
            let f: Vec<&str> = line.split_whitespace().collect();
            let n = |k: usize| f[k].parse::<i32>().unwrap();
            let mut world = crate::boot(&crate::tests_support::synthetic_save(), 0);
            world.difficulty = n(1) as u8;
            world.research_settings.flags = crate::loaded_flags(n(0) as u16);
            assert_eq!(i32::from(world.research_settings.flags), n(7), "{line}");
            // As the parser fills it: an ordinary file has no parameters.
            let scenario = n(0) & 0xc0 != 0;
            let parameter = |k| if scenario { n(k) as i16 } else { 0 };
            world.calendar = Some(CalendarSettings {
                launch_turn: n(2) as i16,
                increment: parameter(3),
                start_year: parameter(4),
                maximum_turns: parameter(5),
            });
            assert_eq!(
                i32::from(world.scenario_limit().unwrap_or(0)),
                n(8),
                "{line}"
            );
            assert_eq!(world.briefing_end().unwrap().0, n(9), "{line}");
            // The round's date test on every turn, from the value a game reads here.
            let limit = world.scenario_limit().unwrap_or(0);
            let (mut warned, mut ended) = (-1, -1);
            for turn in 0..701 {
                world.turn = turn;
                let year = world.date().unwrap().0 as i16;
                let step = crate::victory::date_step(n(7) as u16, 0, limit, turn, year);
                use crate::victory::DateStep::*;
                match step {
                    ScenarioWarning if warned < 0 => warned = i32::from(turn),
                    ScenarioEnd | Retire => {
                        ended = i32::from(turn);
                        break;
                    }
                    _ => {}
                }
            }
            assert_eq!((warned, ended), (n(10), n(11)), "{line}");
            *ends.entry(f[12]).or_insert(0) += 1;
        }
        assert_eq!(ends.values().sum::<i32>(), 1500);
        // The date test asks for flag 0x80 before it looks at the limit (`0x473ed9`).
        let mut world = crate::boot(&crate::tests_support::synthetic_save(), 0);
        world.calendar.as_mut().unwrap().maximum_turns = 50;
        assert_eq!(world.scenario_limit(), None);
        world.research_settings.flags |= 0x80;
        assert_eq!(world.scenario_limit(), Some(50));
        assert!(ends["limit"] > 300 && ends["2020"] > 300, "{ends:?}");
    }
}
