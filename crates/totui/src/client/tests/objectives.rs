//! Which cities count, where it is told, and of which cities it is not.
use super::*;

/// The Fall of Rome as the West Romans, or nothing without an installation.
fn rome(scratch: &Path) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    let mut c = seeded_client(home, scratch.join("saves"));
    c.pick_scenario("FallRome/ROMFALL.scn").ok()?;
    key(&mut c, "Enter");
    c.view()?;
    Some(c)
}

/// The own cities' points are what F9 counts, and the city's window, Find City and F1 say the same.
#[test]
fn objectives_are_told_where_the_city_is() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let v = c.view().unwrap();
    let own = v.observation.civ;
    let mine = v.observation.cities.iter().filter(|x| x.owner == own);
    let sum: i32 = mine.map(|x| c.objective_points(&v, x.index)).sum();
    let rule = super::super::result::installed_rule(&c.home);
    let session = &c.loaded.as_ref().unwrap().session;
    let standing = session.standing(rule).objectives.unwrap();
    assert_eq!(sum, standing.own);
    assert!(sum > 20);

    c.action(Action::FindCity).unwrap();
    let rows = c.current_choices();
    let row = |name: &str| rows.iter().find(|r| r.1.starts_with(name)).unwrap();
    assert!(row("Roma").1.contains("Objective x"), "{}", row("Roma").1);
    assert!(row("Roma").1.ends_with(" · yours"), "{}", row("Roma").1);
    let of_others = |r: &&(i32, String)| r.1.contains("Objective") && !r.1.ends_with("yours");
    let theirs = rows.iter().find(of_others);
    assert!(theirs.is_some(), "whose the others are");
    assert!(rows.iter().any(|r| !r.1.contains("Objective")));
    key(&mut c, "Escape");

    key(&mut c, "F1");
    let said = texts_of(&c);
    assert!(said.iter().any(|t| t.starts_with("Objective")), "{said:?}");
    key(&mut c, "Escape");

    let roma = v.observation.cities.iter().find(|x| x.name == "Roma");
    let roma = roma.unwrap().index;
    let words = c.objective_words(&v, roma).unwrap();
    c.city = v.cities.iter().copied().find(|e| e.slot == roma);
    c.action(Action::OpenCity).unwrap();
    assert!(texts_of(&c).contains(&words), "{words}");
    key(&mut c, "Escape");
    let sign = c.objective_sign(&v, roma).unwrap();
    c.center_on(
        v.observation
            .cities
            .iter()
            .find(|x| x.index == roma)
            .unwrap()
            .x,
        v.observation
            .cities
            .iter()
            .find(|x| x.index == roma)
            .unwrap()
            .y,
    );
    assert!(texts_of(&c).contains(&sign), "{sign}");
}

/// Of a city that is not known nothing is told, and of one out of sight what was last seen: a flag that a script takes away
/// there is still told, and gone once somebody sees it.
#[test]
fn an_objective_is_told_as_last_seen() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let v = c.view().unwrap();
    let known = |i: usize| v.observation.cities.iter().any(|x| x.index == i);
    assert!(v.objectives.iter().all(|o| known(o.city)));
    let session = &mut c.loaded.as_mut().unwrap().session;
    let own = v.observation.civ;
    let mut far = None;
    let mut hidden = Vec::new();
    session.edit_world_for_tests(|w, _| {
        // More than four squares from all that is ours.
        let ours = (w.cities.iter().filter(|c| c.owner == u16::from(own))).map(|c| (c.x, c.y));
        let units = (w.units.iter().filter(|u| u.owner == own)).map(|u| (u.x, u.y));
        let ours: Vec<_> = ours.chain(units).collect();
        let near = |x: u16, y: u16| {
            let mut all = ours.iter();
            all.any(|o| o.0.abs_diff(x) + o.1.abs_diff(y) <= 8)
        };
        for o in &v.objectives {
            let city = &mut w.cities[o.city];
            if city.owner != u16::from(own) && !near(city.x, city.y) && o.worth > 0 {
                city.flags &= !0x1400_0000;
                far = Some(*o);
                break;
            }
        }
        for (i, city) in w.cities.iter_mut().enumerate() {
            if city.city_id != 0 && !known(i) {
                city.flags |= 0x0400_0000;
                hidden.push(i);
            }
        }
    });
    let far = far.expect("an objective out of sight");
    let now = c.view().unwrap();
    assert!(now.objectives.contains(&far));
    assert!(hidden.iter().all(|&i| c.objective_words(&now, i).is_none()));
}

/// In a game that objectives do not decide no city is marked.
#[test]
fn an_ordinary_game_has_no_objectives() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let v = c.view().unwrap();
    assert!(v.objectives.is_empty());
    c.action(Action::FindCity).unwrap();
    assert!(c.current_choices().iter().all(|r| !r.1.contains('·')));
}
