//! What a person's cities say of their turn, and the reports that name what they speak of.
use super::*;
use engine::city_told::CityTold::{self, *};
use engine::human::Notice;

const WORDS: &str = "@DISORDER\n@title=Domestic Advisor\n@width=280\nRiot in %STRING0.  Mayor\nflees!\n\n\
@FAMINE0\nNo food in %STRING0.\n%STRING1 lost.\n\n@FURTHERGROWTH\n%STRING0 wants %STRING1.\n\n\
@INHOCK\n%STRING0 sells %STRING1.\n%STRING1 brings %NUMBER0 gold.\n\n@WELOVEKING\nLong live the %STRING1 of %STRING0!\n\n";

fn told(c: &mut Client, all: &[CityTold]) -> Vec<String> {
    let mut v = c.view().unwrap();
    let city = v.observation.cities[0].index;
    v.notices = all.iter().map(|&t| Notice::City(city, t)).collect();
    c.pollution_news(&v)
}

fn playing(f: &Fixture) -> Client {
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c
}

#[test]
fn a_citys_words_name_what_they_speak_of() {
    let f = Fixture::new();
    let mut c = playing(&f);
    let (settlers, temple) = (c.item_name(0), c.item_name(-4));
    let ours = told(
        &mut c,
        &[
            Disorder,
            Hunger(Some(0)),
            Hunger(None),
            NeedsToGrow(4),
            Unsupported(0),
            Sold(4, 40),
            Restored,
        ],
    );
    assert_eq!(
        ours,
        [
            "Athena is in disorder.".to_string(),
            format!("Athena has no food left. {settlers} are lost."),
            "Athena has no food left. People starve.".into(),
            format!("Athena cannot grow without {temple}."),
            format!("Athena cannot support {settlers}. The unit is disbanded."),
            format!("Athena cannot pay for {temple}. It is sold for 40 gold."),
            "Order is restored in Athena.".into(),
        ]
    );
    fs::write(f.rules_root().join("Original/Game.txt"), WORDS).unwrap();
    let mut c = playing(&f);
    let all = [Disorder, Hunger(Some(0)), NeedsToGrow(4), Sold(4, 40)];
    assert_eq!(
        told(&mut c, &all),
        [
            "Riot in Athena.  Mayor flees!".to_string(),
            format!("No food in Athena. {settlers} lost."),
            format!("Athena wants {temple}."),
            format!("Athena sells {temple}. {temple} brings 40 gold."),
        ]
    );
    let v = c.view().unwrap();
    let title = c.ruler_title(&v);
    assert_eq!(
        told(&mut c, &[KingsDay]),
        [format!("Long live the {title} of Athena!")]
    );
}

/// In the list each leads to its city, and what only counts them says nothing twice.
#[test]
fn a_citys_words_are_listed_with_their_place() {
    let f = Fixture::new();
    let mut c = playing(&f);
    c.chronicle = Default::default();
    let mut v = c.view().unwrap();
    let city = v.observation.cities[0].clone();
    v.notices = vec![
        Notice::Starved(city.index),
        Notice::City(city.index, Hunger(None)),
        Notice::UnitDisbanded(3),
    ];
    let words = "Athena has no food left. People starve.";
    let lines = [String::new(), words.into(), String::new()];
    c.list_news(&v, &lines);
    assert_eq!(c.chronicle.words_for_tests(), [words]);
    assert_eq!(c.chronicle.places_for_tests(), [Some((city.x, city.y))]);
}

/// With the list off a box says what costs something at once; the rest is among the messages.
#[test]
fn the_box_has_the_troubles_and_an_end() {
    let f = Fixture::new();
    let mut c = playing(&f);
    unlisted(&mut c);
    told(&mut c, &[FoodLow, Restored, KingsDay, NeedsToGrow(9)]);
    let v = c.view().unwrap();
    c.open_news(&v);
    assert!(c.modal.is_none());
    assert_eq!(told(&mut c, &[Disorder; 9]).len(), 9);
    c.open_news(&v);
    let lines = news_box(&c);
    assert_eq!(lines.len(), 7, "{lines:?}");
    assert_eq!(lines[6], "3 more from the cities: see World > Messages.");
}

#[test]
fn reports_have_names_for_numbers_and_the_wonders_of_all() {
    let f = Fixture::new();
    let mut c = playing(&f);
    let own = c.view().unwrap().observation.civ;
    let name = |c: &Client, civ| c.loaded.as_ref().unwrap().session.names_of(civ).plural;
    let mine = format!("{} (you)", name(&c, own));
    let table = |c: &Client, family| c.report_table(family).unwrap();
    let ranked = table(&c, ReportFamily::RankedCities);
    assert_eq!(ledger::said(&ranked.rows[0].cells[2]), mine);
    // The table of all is the second page.
    c.second_page = true;
    let score = table(&c, ReportFamily::Score);
    c.second_page = false;
    assert!(score.rows.iter().any(|r| ledger::said(&r.cells[0]) == mine));
    assert!(score
        .rows
        .iter()
        .all(|r| ledger::said(&r.cells[0]).parse::<u8>().is_err()));
    let best = table(&c, ReportFamily::Demographics);
    assert!(best
        .rows
        .iter()
        .all(|r| ledger::said(&r.cells[3]).parse::<u8>().is_err()));
    let none = table(&c, ReportFamily::Wonders);
    assert!(none.rows.is_empty());
    assert_eq!(none.footer, ["None yet"]);
}
