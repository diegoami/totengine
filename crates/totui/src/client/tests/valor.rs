//! The question before a tired unit attacks, the news of a promotion, and the Foreign Minister.
use super::*;

/// The person's first unit stands beside a unit of civ 2's, with `left` of a move.
fn front(f: &Fixture, left: u32) -> (Client, Entity, (u16, u16)) {
    let mut c = f.client();
    start(&mut c);
    let unit = c.view().unwrap().units[0];
    let own = c.view().unwrap().observation;
    let own = own.units.iter().find(|u| u.index == unit.slot).unwrap();
    let to = (own.x + 2, own.y);
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| {
        w.units[unit.slot].moves_left = left;
        w.units[unit.slot].veteran = false;
        let mut foe = w.units[unit.slot].clone();
        (foe.id, foe.owner, foe.x, foe.y) = (900, 2, to.0, to.1);
        w.units.push(foe);
    });
    (c, unit, to)
}

fn ask(c: &mut Client, unit: Entity, to: (u16, u16)) {
    let revision = c.view().unwrap().revision;
    c.open(Modal::Confirm {
        command: Command::Move { unit, to },
        revision,
        label: "Attack?".into(),
    });
}

fn labels(c: &Client) -> Vec<String> {
    c.buttons().into_iter().map(|b| b.label).collect()
}

#[test]
fn a_tired_unit_is_asked_for() {
    let f = Fixture::new();
    let (mut c, unit, to) = front(&f, 1);
    let whole = c.view().unwrap().observation.movement_parts;
    assert!(whole > 1);
    ask(&mut c, unit, to);
    let words = format!("fights with 1/{whole} of its strength.");
    assert!(c.fatigue().unwrap().text[0].contains(&words));
    assert_eq!(labels(&c), ["Attack [Enter]", "Let it rest [Esc]"]);
    // A walk is no fight.
    ask(&mut c, unit, (to.0, to.1 + 2));
    assert!(c.fatigue().is_none());
    // Nor is a rested unit asked for.
    let (mut c, unit, to) = front(&f, whole);
    ask(&mut c, unit, to);
    assert!(c.fatigue().is_none());
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@FATIGUE\n@title=Fatigue\nTired, Sire: %NUMBER0/%NUMBER1 strength.\n\n\"Charge!\"\n\"Rest.\"\n\n",
    )
    .unwrap();
    let (mut c, unit, to) = front(&f, 2);
    ask(&mut c, unit, to);
    assert_eq!(
        c.fatigue().unwrap().text,
        [format!("Tired, Sire: 2/{whole} strength.")]
    );
    assert_eq!(labels(&c), ["Charge! [Enter]", "Rest. [Esc]"]);
}

#[test]
fn a_new_veteran_is_told_once_and_leads_to_its_place() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    key(&mut c, "c");
    c.chronicle = Default::default();
    let unit = c.view().unwrap().units[0];
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| w.units[unit.slot].veteran = true);
    key(&mut c, "c");
    let v = c.view().unwrap();
    let u = v.observation.units.iter().find(|u| u.index == unit.slot);
    let u = u.unwrap();
    let name = c.item_name(u.type_id as i8);
    let words = format!("Your {name} has proved itself and is a veteran now.");
    assert_eq!(c.chronicle.words_for_tests(), [words.as_str()]);
    assert_eq!(c.chronicle.places_for_tests(), [Some((u.x, u.y))]);
    key(&mut c, "c");
    assert_eq!(c.chronicle.words_for_tests().len(), 1);
}

/// Without an embassy the minister knows the treaty alone; with one, all that `ForeignCiv` has.
#[test]
fn the_minister_tells_what_an_embassy_knows() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let me = usize::from(c.view().unwrap().observation.civ);
    let set = |c: &mut Client, word: u32| {
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_world_for_tests(|w, _| {
            w.diplomacy[me][2] = word;
            w.ai_state.alive_mask |= 4;
            w.ai_state.power_ranks[me] = 7;
            w.ai_state.reputation[me] = 1;
            (w.treasury[2], w.governments[2]) = (321, 2);
            w.techs[2][0] = 0b11;
            w.techs[me][0] = 0b110;
        });
    };
    set(&mut c, 1 | 0x2000);
    c.action(Action::Contacts).unwrap();
    let seen = texts_of(&c);
    let says = |seen: &[String], w: &str| seen.iter().any(|t| t.contains(w));
    assert!(says(
        &seen,
        "Our power is Supreme and our reputation is Excellent."
    ));
    assert!(says(&seen, "No Embassy") && !says(&seen, "321"), "{seen:?}");
    assert!(!labels(&c).contains(&"Intelligence".to_string()));
    assert!(c.action(Action::Intelligence(2)).is_err());
    set(&mut c, 1 | 0x2000 | 0x80);
    let before = c.checkpoint().unwrap();
    c.action(Action::Contacts).unwrap();
    assert!(says(&texts_of(&c), "Monarchy · 321 gold"));
    c.action(Action::Intelligence(2)).unwrap();
    let Some(Modal::Reading(reading)) = &c.modal else {
        panic!("{}", c.status)
    };
    let page = reading.page().unwrap().lines.join(" ");
    let tech = |id| c.tech_name(id);
    assert!(page.contains(&format!("They know and we do not: {}.", tech(0))));
    let ours = page.split("We know and they do not: ").nth(1).unwrap();
    let ours = ours.split('.').next().unwrap();
    let ours: Vec<String> = ours.split(", ").map(String::from).collect();
    assert!(
        ours.contains(&tech(2)) && !ours.contains(&tech(1)),
        "{page}"
    );
    key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::Contacts)));
    assert_eq!(c.checkpoint().unwrap(), before, "to be looked at only");
}
