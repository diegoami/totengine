//! The words for what a person hears of the computer civs ([`Dispatch`]), for the clients and the seat of another program.
//!
//! The player's `Game.txt` has most of them, by the original's own keys; without it, as with the open demo, and where the
//! original says nothing (theft, sabotage, poison, pillage, the end of trade), they are ours. An emissary's words are the
//! client's own (`client::emissary`).

use engine::human::{CivNames, Deed, Dispatch, PactNews, Side, Work};

/// What the words are filled with.
pub trait Names {
    fn civ(&self, civ: u8) -> CivNames;
    /// The person's civ.
    fn own(&self) -> u8;
    /// A unit type, or an improvement as `-id`.
    fn item(&self, item: i8) -> String;
    fn advance(&self, id: usize) -> String;
    /// "near Sparta", "at (3, 5)".
    fn place(&self, at: (u16, u16)) -> String;
    /// The text of a box in the player's `Game.txt`, a line after the other.
    fn game_text(&self, key: &str) -> Option<String>;
}

/// The first wonder's number among the improvements.
const FIRST_WONDER: u8 = 40;

/// "the ", where the original has it before a wonder's name (`0x53d687`).
fn article(wonder: u8) -> &'static str {
    if matches!(wonder, 0..=6 | 19 | 20 | 23..) {
        "the "
    } else {
        ""
    }
}

/// The box `key`, or our words, with its `%STRING0`, `%STRING1`, ...
fn boxed(names: &dyn Names, key: &str, ours: &str, with: &[&str]) -> String {
    let native = names.game_text(key).filter(|t| !t.trim().is_empty());
    let mut text = native.unwrap_or_else(|| ours.into()).replace('^', "");
    for (i, word) in with.iter().enumerate() {
        text = text.replace(&format!("%STRING{i}"), word);
    }
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn mission(names: &dyn Names, civ: u8, city: &str, deed: Deed) -> String {
    let spy = format!("{} Diplomats", names.civ(civ).adjective);
    match deed {
        Deed::Foiled => format!("{spy} were caught at the gates of {city}."),
        Deed::Stole { advance } => {
            let what = names.advance(usize::from(advance));
            format!("{spy} stole {what} in {city}.")
        }
        Deed::Sabotaged { improvement: None } => {
            format!("{spy} sabotaged the production of {city}.")
        }
        Deed::Sabotaged {
            improvement: Some(i),
        } => format!("{spy} destroyed {} in {city}.", names.item(-(i as i8))),
        Deed::Poisoned => format!("{spy} poisoned the water of {city}."),
        Deed::Bombed => format!("{spy} set off a nuclear device in {city}!"),
    }
}

fn wonder(names: &dyn Names, civ: u8, wonder: u8, work: Work, city: Option<&str>) -> String {
    let name = |w: u8| names.item(-((FIRST_WONDER + w) as i8));
    let (who, what) = (names.civ(civ), name(wonder));
    match work {
        Work::Begun => boxed(
            names,
            "STARTWONDER",
            "The %STRING1 have begun to build a wonder: %STRING2.",
            &["", &who.plural, &what],
        ),
        Work::ChangedFrom(old) => boxed(
            names,
            "SWITCHWONDER",
            "The %STRING1 have left %STRING2 and now build %STRING3.",
            &["", &who.plural, &name(old), &what],
        ),
        Work::GivenUp => boxed(
            names,
            "ABANDONWONDER",
            "The %STRING1 have given up building %STRING2.",
            &["", &who.plural, &what],
        ),
        Work::Built => boxed(
            names,
            "BUILT2",
            "%STRING0 (%STRING2) %STRING3 %STRING1.",
            &[city.unwrap_or("?"), &what, &who.adjective, "builds"],
        ),
    }
}

fn pact(names: &dyn Names, civ: u8, other: u8, pact: PactNews) -> String {
    let (key, ours) = match pact {
        PactNews::Peace => (
            "SIGNPEACE",
            "The %STRING0 and the %STRING1 have made peace.",
        ),
        // The original's box also names whom it is against.
        PactNews::Alliance => ("", "The %STRING0 and the %STRING1 have become allies."),
        PactNews::War => ("DECLAREWAR", "The %STRING0 and the %STRING1 are at war."),
        PactNews::PeaceBroken => (
            "CANCELPEACE",
            "The %STRING0 and the %STRING1 have broken their peace.",
        ),
        PactNews::AllianceEnded => (
            "CANCELALLIED",
            "The %STRING0 and the %STRING1 are no longer allies.",
        ),
        PactNews::WarOver => (
            "WARENDS",
            "The war of the %STRING0 and the %STRING1 is over.",
        ),
    };
    let (a, b) = (names.civ(civ).plural, names.civ(other).plural);
    boxed(names, key, ours, &[&a, &b])
}

/// What the news is, in a word: the original's key where it has a box for it.
pub fn section(news: &Dispatch) -> &'static str {
    match news {
        Dispatch::Spoke { key, .. } => key,
        Dispatch::Attacked { .. } => "ATTACKED",
        Dispatch::Gone { .. } => "GONE",
        Dispatch::CityLost { .. } => "CITYCAPTURE",
        Dispatch::Revolt { .. } => "CIVILWAR",
        Dispatch::Mission { deed, .. } => match deed {
            Deed::Foiled => "FOILEDAGAIN",
            Deed::Stole { .. } => "STEAL",
            Deed::Sabotaged { improvement: None } => "SABOTAGETWO",
            Deed::Sabotaged { .. } => "SABOTAGEONE",
            Deed::Poisoned => "WATERSUPPLY",
            Deed::Bombed => "PLANTEDNUKE",
        },
        Dispatch::Embassy { .. } => "ENEMYEMBASSY",
        Dispatch::Investigated { .. } => "ENEMYINVESTIGATE",
        Dispatch::NukeStopped { .. } => "SDI",
        Dispatch::Bribed { .. } => "DESERTED",
        Dispatch::SneakAttack {
            broke_cease_fire, ..
        } => {
            if *broke_cease_fire {
                "BREAKCEASE"
            } else {
                "SNEAK"
            }
        }
        Dispatch::WonderLost { .. } => "LOSTWONDER",
        Dispatch::AdvanceTaken { .. } => "TOOKCIV",
        Dispatch::Partisans { .. } => "PARTISANS",
        Dispatch::EnvoyExpelled { .. } => "UPYOURS",
        // The original has no box for these two.
        Dispatch::Pillaged { .. } => "PILLAGED",
        Dispatch::TradeEnded { .. } => "TRADEENDED",
        Dispatch::Wonder { work, .. } => match work {
            Work::Begun => "STARTWONDER",
            Work::ChangedFrom(_) => "SWITCHWONDER",
            Work::GivenUp => "ABANDONWONDER",
            Work::Built => "BUILT2",
        },
        Dispatch::CapitalMoved { .. } => "MOVECAPITAL",
        Dispatch::CityTaken { side, .. } => match side {
            Side::AllyWon => "CITYWINALLY",
            Side::AllyLost => "CITYLOSEALLY",
            Side::Others => "CITYCAPTURE2",
        },
        Dispatch::Pact { pact, .. } => match pact {
            PactNews::Peace => "SIGNPEACE",
            PactNews::Alliance => "SIGNALLIED",
            PactNews::War => "DECLAREWAR",
            PactNews::PeaceBroken => "CANCELPEACE",
            PactNews::AllianceEnded => "CANCELALLIED",
            PactNews::WarOver => "WARENDS",
        },
        Dispatch::CivDestroyed { .. } => "DESTROYED",
        Dispatch::CivilWar { .. } => "SCHISM",
    }
}

/// The news in a line. For a [`Dispatch::Spoke`] nothing but its key: the client words an emissary.
pub fn text(news: &Dispatch, names: &dyn Names) -> String {
    let plural = |civ: u8| names.civ(civ).plural;
    let adjective = |civ: u8| names.civ(civ).adjective;
    match news {
        Dispatch::Spoke { civ, key, gold, .. } => format!("{}: {key} {gold}", plural(*civ)),
        Dispatch::Attacked {
            civ,
            kind,
            at,
            lost,
            won,
        } => {
            let place = names.place(*at);
            let attacker = kind.map_or_else(
                || plural(*civ),
                |k| format!("{} {}", adjective(*civ), names.item(k as i8)),
            );
            let units: Vec<String> = lost.iter().map(|&k| names.item(k as i8)).collect();
            match (won, units.is_empty()) {
                (true, false) => {
                    format!("{attacker} attacked {place}. We lost: {}.", units.join(", "))
                }
                (true, true) => format!("{attacker} attacked {place}."),
                (false, _) => format!("{attacker} attacked {place} and lost."),
            }
        }
        Dispatch::Gone { town, at, lost } => {
            let units: Vec<String> = lost.iter().map(|&k| names.item(k as i8)).collect();
            let units = units.join(", ");
            match town {
                Some(town) => format!("Lost with {town}: {units}."),
                None => format!("We no longer have {units} ({}).", names.place(*at)),
            }
        }
        Dispatch::CityLost {
            civ,
            name,
            gold,
            razed,
            ..
        } => {
            if *razed {
                return format!("{} destroy {name}.", plural(*civ));
            }
            let ours = "%STRING1 %STRING3 %STRING0. %NUMBER0 gold pieces plundered.";
            boxed(names, "CITYCAPTURE", ours, &[name, &plural(*civ), "", "capture"])
                .replace("%NUMBER0", &gold.to_string())
        }
        Dispatch::Revolt { civ, city } => boxed(
            names,
            "CIVILWAR",
            "The people of %STRING1 rise against the %STRING0. %STRING2 gold is behind it: the city changes hands without a battle.",
            &[&plural(names.own()), city, &adjective(*civ)],
        ),
        Dispatch::Mission { civ, city, deed } => mission(names, *civ, city, *deed),
        Dispatch::Embassy { civ, city } => format!(
            "{} ({city})",
            boxed(
                names,
                "ENEMYEMBASSY",
                "The %STRING0 have opened an embassy.",
                &[&plural(*civ)],
            )
        ),
        Dispatch::Investigated { civ, city } => boxed(
            names,
            "ENEMYINVESTIGATE",
            "The %STRING0 have looked over %STRING1.",
            &[&plural(*civ), city],
        ),
        Dispatch::NukeStopped { civ, city } => format!(
            "{} ({})",
            boxed(
                names,
                "SDI",
                "The SDI Defense of %STRING0 stops a nuclear missile!",
                &[city],
            ),
            plural(*civ)
        ),
        Dispatch::Bribed { civ, kind, at } => {
            let own = adjective(names.own());
            let text = boxed(
                names,
                "DESERTED",
                "%STRING0 %STRING1 bribed by %STRING2!",
                &[&own, &names.item(*kind as i8), &plural(*civ)],
            );
            format!("{text} ({})", names.place(*at))
        }
        Dispatch::SneakAttack {
            civ,
            broke_cease_fire,
        } => {
            if *broke_cease_fire {
                let ours = "The %STRING0 have broken the cease-fire!";
                boxed(names, "BREAKCEASE", ours, &[&plural(*civ)])
            } else {
                let ours = "Sneak attack by %STRING0 forces!";
                boxed(names, "SNEAK", ours, &[&adjective(*civ)])
            }
        }
        Dispatch::WonderLost { wonder, .. } => boxed(
            names,
            "LOSTWONDER",
            "With the city we have lost %STRING2%STRING1!",
            &[
                "",
                &names.item(-((FIRST_WONDER + wonder) as i8)),
                article(*wonder),
            ],
        ),
        Dispatch::AdvanceTaken { civ, advance } => boxed(
            names,
            "TOOKCIV",
            "The %STRING0 take the secret of %STRING1 from us!",
            &[&plural(*civ), &names.advance(usize::from(*advance))],
        ),
        Dispatch::Partisans { city } => boxed(
            names,
            "PARTISANS",
            "%STRING0 partisans gather around %STRING1!",
            &[&adjective(names.own()), city],
        ),
        Dispatch::EnvoyExpelled { civ, kind, at } => format!(
            "{} ({}, {})",
            boxed(
                names,
                "UPYOURS",
                "Our %STRING1 was sent home.",
                &[&adjective(names.own()), &names.item(*kind as i8)],
            ),
            plural(*civ),
            names.place(*at)
        ),
        Dispatch::Pillaged { civ, at } => {
            format!("{} units pillage {}.", adjective(*civ), names.place(*at))
        }
        Dispatch::TradeEnded { city, with } => {
            format!("The trade of {city} with {with} has ended.")
        }
        Dispatch::Wonder {
            civ,
            wonder: which,
            work,
            city,
        } => wonder(names, *civ, *which, *work, city.as_deref()),
        Dispatch::CapitalMoved { civ, city } => boxed(
            names,
            "MOVECAPITAL",
            "The %STRING1 capital is now %STRING0.",
            &[city, &adjective(*civ)],
        ),
        Dispatch::CityTaken {
            civ,
            from,
            city,
            side,
        } => match side {
            Side::AllyWon => boxed(
                names,
                "CITYWINALLY",
                "Our allies, the %STRING1, have %STRING4 the %STRING2 city of %STRING0.",
                &[city, &plural(*civ), &adjective(*from), "", "captured"],
            ),
            Side::AllyLost => boxed(
                names,
                "CITYLOSEALLY",
                "Our allies, the %STRING2, have lost %STRING0 to the %STRING1.",
                &[city, &plural(*civ), &plural(*from)],
            ),
            Side::Others => boxed(
                names,
                "CITYCAPTURE2",
                "The %STRING1 %STRING3 the %STRING2 city of %STRING0.",
                &[city, &plural(*civ), &adjective(*from), "capture"],
            ),
        },
        Dispatch::Pact {
            civ,
            other,
            pact: what,
        } => pact(names, *civ, *other, *what),
        Dispatch::CivDestroyed { civ, by: Some(by) } => boxed(
            names,
            "DESTROYED",
            "The %STRING0 civilization has been destroyed by the %STRING1.",
            &[&adjective(*civ), &plural(*by)],
        ),
        Dispatch::CivDestroyed { civ, by: None } => {
            format!("The {} civilization is no more.", adjective(*civ))
        }
        Dispatch::CivilWar { civ, rebels } => boxed(
            names,
            "SCHISM",
            "With its capital gone the %STRING0 empire splits: the %STRING1 go their own way.",
            &[&adjective(*civ), &plural(*rebels)],
        ),
    }
}
