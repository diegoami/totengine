//! When a scenario plays, for the start screen and the scenario's page. The numbers are the engine's
//! ([`engine::calendar`]). The original writes a calendar of months without an era, `Oct 219` for a month before Christ as
//! for one after; here the era is said where the number tells it. In a game the date stays as the original writes it.
use engine::calendar::{date_text, DateStyle};
use tot_kit::{Labels, MONTH_LABEL};

const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];
/// What installations and authors call the two eras, without dots and spaces.
const ERAS: [&str; 10] = [
    "bc", "ad", "bce", "ce", "avjc", "apjc", "vchr", "nchr", "ac", "dc",
];

pub type Date = (i32, DateStyle);

fn before_christ((n, style): Date) -> bool {
    match style {
        DateStyle::Months => n <= 0,
        DateStyle::Years => n < 0,
    }
}

/// The date with its era.
pub fn told(date: Date, labels: Option<&Labels>) -> String {
    let words = date_text(date.0, date.1, labels);
    if date.1 != DateStyle::Months || !before_christ(date) {
        return words;
    }
    let era = labels.and_then(|l| l.get(0)).map(str::trim);
    format!(
        "{words} {}",
        era.filter(|e| !e.is_empty()).unwrap_or("B.C.")
    )
}

/// From the one to the other; in months before Christ the era stands once, behind both.
pub fn span(from: Date, to: Date, labels: Option<&Labels>) -> String {
    let (first, last) = (told(from, labels), told(to, labels));
    if first == last {
        return first;
    }
    let months = from.1 == DateStyle::Months && before_christ(from) && before_christ(to);
    match months {
        true => format!("{} to {last}", date_text(from.0, from.1, labels)),
        false => format!("{first} to {last}"),
    }
}

/// Its place in time, in months, if the calendar is one of this world: its months, or its era, are called as anywhere
/// else. `own` are the scenario's own words, `installed` those of the installation, which may be in another language.
pub fn place((n, style): Date, own: Option<&Labels>, installed: Option<&Labels>) -> Option<i64> {
    let plain = |w: &str| {
        let letters = w.chars().filter(|c| c.is_alphanumeric());
        letters.flat_map(char::to_lowercase).collect::<String>()
    };
    let word = |labels: Option<&Labels>, at: usize| labels.and_then(|l| l.get(at)).map(&plain);
    let (at, known): (usize, Vec<&str>) = match style {
        DateStyle::Months => {
            let month = if n > 0 { n % 12 } else { 11 + n % 12 } as usize;
            (MONTH_LABEL + month, vec![MONTHS[month]])
        }
        DateStyle::Years => (usize::from(n >= 0), ERAS.to_vec()),
    };
    if let Some(own) = word(own, at) {
        let usual = match style {
            DateStyle::Months => known.iter().any(|k| own.starts_with(k)),
            DateStyle::Years => known.contains(&own.as_str()),
        };
        if !usual && word(installed, at) != Some(own) {
            return None;
        }
    }
    Some(match style {
        DateStyle::Months => i64::from(n),
        DateStyle::Years => i64::from(n) * 12,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use DateStyle::{Months, Years};

    #[test]
    fn the_era_is_said_where_the_number_has_it() {
        // Hannibal: October 219 to September 202.
        let (from, to) = ((-2619, Months), (-2416, Months));
        assert_eq!(date_text(from.0, from.1, None), "Sept 218");
        assert_eq!(told(from, None), "Sept 218 B.C.");
        assert_eq!(span(from, to, None), "Sept 218 to Aug 201 B.C.");
        assert_eq!(told((5159, Months), None), "Dec 429");
        assert_eq!(
            span((-1, Months), (13, Months), None),
            "Nov 0 B.C. to Feb 1"
        );
        assert_eq!(told((-1200, Years), None), "1200 B.C.");
        let both = span((-1200, Years), (-455, Years), None);
        assert_eq!(both, "1200 B.C. to 455 B.C.");
        assert_eq!(span((1500, Years), (1500, Years), None), "A.D. 1500");
    }

    #[test]
    fn only_a_calendar_of_this_world_has_a_place_in_time() {
        let labels = |bc: &str, ad: &str| Labels::parse(&format!("@LABELS\n2\n{bc}\n{ad}\n"));
        let fantasy = labels("First Age", "Second Age");
        assert_eq!(place((10, Years), fantasy.as_ref(), None), None);
        assert_eq!(place((-10, Years), fantasy.as_ref(), None), None);
        let turns = labels("Turn", "Turn");
        assert_eq!(place((10, Years), turns.as_ref(), None), None);
        let plain = labels("BC", "AD");
        assert_eq!(place((10, Years), plain.as_ref(), None), Some(120));
        // An installation's own language is no fantasy.
        let german = labels("v.u.Z.", "u.Z.");
        let own = german.as_ref();
        assert_eq!(place((-5, Years), own, own), Some(-60));
        assert_eq!(place((-5, Years), own, None), None);
        // Years and months lie in one line.
        let of = |d| place(d, None, None).unwrap();
        assert!(of((-1200, Years)) < of((-2619, Months)));
        assert!(of((-2619, Months)) < of((5159, Months)));
        assert!(of((5159, Months)) < of((1500, Years)));
    }
}
