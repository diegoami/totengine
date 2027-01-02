//! The program for standard games (`tools/player/tweaks/standard_games.py`) beside a person, in a game from the page.
use super::*;
use crate::programs::{all, made_up, World};
use crate::seat::record::{Game, Record};
use std::collections::BTreeMap;

const MODULE: &str = "tweaks.standard_games";

/// A new game with the settings of its tests, for the n-th people, with the program beside the person.
fn begun(scratch: &Path, seed: u64, tribe: usize) -> Option<Client> {
    let home = home()?;
    let mut p = all().iter().find(|p| p.id == "civil-war-south")?.clone();
    (p.id, p.name) = ("new-world".into(), "the builder of ships".into());
    (p.scenario, p.mark, p.civ, p.side) = Default::default();
    (p.module, p.sacrifices) = (MODULE.into(), None);
    p.world = Some(World {
        kind: "original".into(),
        size: [50, 80],
        sides: 5,
    });
    p.measured.truncate(1);
    (p.measured[0].difficulty, p.measured[0].barbarians) = (2, 2);
    made_up(vec![p]);
    let mut c = Client::with_fallback(home, scratch.join("saves"), None);
    c.seed = seed.to_string();
    c.stage_w = 1366.;
    press(&mut c, "New Game");
    c.wizard.as_mut().unwrap().people_for_tests(tribe);
    c.stops.list_first = true;
    c.options.set_great(crate::client::options::GreatNews::Not);
    press(&mut c, "Begin with the AI partner");
    assert_eq!(
        c.together.as_ref().expect(&c.status).program.id,
        "new-world"
    );
    // The client keeps no record of a game on a generated world; this one is for the comparison.
    let s = session(&c);
    let game = Game {
        scenario: "new".into(),
        civ: s.glance().observation.civ,
        seed,
        opponents: s.seats(),
        settings: Default::default(),
    };
    let mut record = Record::new(game, None);
    record.person(s);
    record.program_on(s, "new-world");
    c.keeper = Some(Keeper::new(record, scratch.join("compared.json")));
    Some(c)
}

/// The same game, from where the program sat down, played by it alone.
fn alone(c: &Client, text: &str, seed: u64, last: i16) -> Vec<Value> {
    let l = c.loaded.as_ref().unwrap();
    let events = l.resources.kind_events();
    let source = Some((&[][..], events));
    let rules = l.resources.rules.clone();
    let s = HumanSession::restore_with(rules, &l.identity, text, source).unwrap();
    let civ = s.glance().observation.civ;
    let voice = Voice::of_a_world(&l.resources, &l.city_styles, civ);
    let game = json!({"scenario": null, "civ": civ, "seed": seed});
    let link = Link::start_with(&python(), &programs::SOURCES, MODULE, &game).unwrap();
    own_game_from(s, voice, link, Adviser::of_the_seat(), last).0
}

fn orders(all: &[Value]) -> Vec<Value> {
    let orders = all.iter().filter(|o| o["action"].is_string());
    orders.cloned().collect()
}

/// Plays with a yes to everything, by the lists. Of each list how long it was made, and each reason with how often it came.
fn play(c: &mut Client, last: i16) -> (Vec<(i16, f64)>, BTreeMap<String, usize>) {
    let (mut times, mut reasons, mut silence) = (Vec::new(), BTreeMap::new(), Silence::new());
    let mut since = Instant::now();
    while c.view().unwrap().phase != Phase::GameOver && turn(c) < last {
        silence.heed(c);
        assert!(c.together.is_some(), "turn {}: {}", turn(c), c.status);
        c.shown_move = None;
        let own = c.view().unwrap().phase == Phase::Human;
        if c.modal.is_some() && c.view().unwrap().decision.is_none() {
            key(c, "Escape");
        } else if c.plan_open() {
            times.push((turn(c), since.elapsed().as_secs_f64()));
            for r in &c.plan().unwrap().rows {
                *reasons.entry(r.why.clone()).or_default() += 1;
            }
            key(c, "Enter");
            key(c, "Enter");
        } else if c.together.as_ref().unwrap().waiting.is_some() {
            let why = waiting(c).words.why.clone();
            *reasons.entry(why).or_default() += 1;
            yes(c);
            since = Instant::now();
        } else {
            send(c, Input::Tick);
            std::thread::sleep(Duration::from_micros(100));
        }
        if !own {
            since = Instant::now();
        }
    }
    (times, reasons)
}

fn same_as_alone(c: &Client, text: &str, seed: u64, last: i16) {
    let (mine, own) = (
        orders(&plain(&record(c))),
        orders(&alone(c, text, seed, last)),
    );
    let same = mine.iter().zip(&own).take_while(|(a, b)| a == b).count();
    assert!(own.len() > 20, "{}", own.len());
    let differ = (mine.get(same), own.get(same));
    assert_eq!(
        same,
        own.len(),
        "of {}: {:?} is not {:?}",
        mine.len(),
        differ.0,
        differ.1
    );
}

/// Its orders are those of its own game, for whichever people.
#[test]
fn it_plays_its_own_standard_game_beside_a_person() {
    for (seed, tribe) in [(3u64, 0), (4, 9)] {
        let scratch = tempfile::tempdir().unwrap();
        let Some(mut c) = begun(scratch.path(), seed, tribe) else {
            return;
        };
        let text = c.checkpoint().unwrap();
        let last = turn(&c) + 20;
        play(&mut c, last);
        same_as_alone(&c, &text, seed, last);
    }
}

/// How long its plans take late in a game, and its reasons: TOTENGINE_GAME=SEED,TRIBE,TURN cargo test --release -p totui --lib --
/// --ignored --nocapture a_long_standard_game
#[test]
#[ignore = "a measurement, many minutes"]
fn a_long_standard_game() {
    let game = std::env::var("TOTENGINE_GAME").unwrap();
    let game: Vec<u64> = game.split(',').map(|n| n.parse().unwrap()).collect();
    let (seed, tribe, end) = (game[0], game[1] as usize, game[2] as i16);
    let scratch = tempfile::tempdir().unwrap();
    let mut c = begun(scratch.path(), seed, tribe).unwrap();
    let text = c.checkpoint().unwrap();
    let mut all = BTreeMap::new();
    let begun = Instant::now();
    while c.view().unwrap().phase != Phase::GameOver && turn(&c) < end {
        let to = (turn(&c) / 25 + 1) * 25;
        let (times, reasons) = play(&mut c, to.min(end));
        for (r, n) in reasons {
            *all.entry(r).or_insert(0) += n;
        }
        let o = &c.view().unwrap().observation;
        let cities = o.cities.iter().filter(|k| k.owner == o.civ).count();
        let most = times.iter().map(|t| t.1).fold(0., f64::max);
        let mean = times.iter().map(|t| t.1).sum::<f64>() / times.len().max(1) as f64;
        eprintln!(
            "civ {} turn {} ({} s): {cities} cities, {} units; the plan {mean:.1} s, at most {most:.1} s, {} lists",
            o.civ, o.turn, begun.elapsed().as_secs(), o.units.iter().filter(|u| u.owner == o.civ).count(), times.len()
        );
    }
    eprintln!("{:?} {}", c.view().unwrap().ending, c.status);
    for (r, n) in &all {
        eprintln!("{n:6} {r}");
    }
    same_as_alone(&c, &text, seed, end);
    eprintln!("the same as alone");
}
