//! A program that is led by the game's own AI and corrected by the common fixes (`tools/player/standard.py`, `tools/player/fixes`),
//! beside a person. On The Fall of Rome, which every installation has.
use super::*;

const LED: &str =
    "from standard import *\nPLAYER = led(use=['guard_objectives', 'spend_gold', 'calm_cities'])\n";

fn sources() -> Vec<(&'static str, &'static str)> {
    let mut all = programs::SOURCES.to_vec();
    all.push(("ours", LED));
    all
}

fn beside(scratch: &Path, seed: u64, lists: bool) -> Option<Client> {
    let mut c = rome(scratch, seed, false)?;
    let game = json!({"scenario": ROME, "civ": 1, "seed": seed});
    let link = Link::start_with(&python(), &sources(), "ours", &game).unwrap();
    let l = c.loaded.as_ref().unwrap();
    let bytes = l.scenario_snapshot.as_ref().unwrap();
    let mut voice = Voice::new(&l.resources, ROME, bytes, 1).unwrap();
    link.say(&voice.hello(&l.session));
    let program = programs::beside(ROME, 1).unwrap();
    c.sit_down(program, link, voice);
    c.stops.list_first = lists;
    Some(c)
}

/// Plays so many turns with a yes to everything, in the lists too; and the program's reasons and lists on the way.
fn play(c: &mut Client, turns: i16) -> (BTreeSet<String>, usize) {
    let last = turn(c) + turns;
    let (mut reasons, mut lists, since) = (BTreeSet::new(), 0, Instant::now());
    while turn(c) < last || c.view().unwrap().phase != Phase::Human {
        assert!(since.elapsed() < Duration::from_secs(400), "{}", c.status);
        assert!(c.together.is_some(), "{}", c.status);
        c.shown_move = None;
        if c.modal.is_some() {
            key(c, "Escape");
        } else if c.plan_open() {
            lists += 1;
            reasons.extend(c.plan().unwrap().rows.iter().map(|r| r.why.clone()));
            key(c, "Enter");
            key(c, "Enter");
        } else if let Some(p) = c.together.as_ref().and_then(|t| t.waiting.as_ref()) {
            reasons.insert(p.words.why.clone());
            yes(c);
        } else {
            send(c, Input::Tick);
        }
    }
    (reasons, lists)
}

fn orders(all: &[Value]) -> Vec<Value> {
    let orders = all.iter().filter(|o| o["action"].is_string());
    orders.cloned().collect()
}

/// Taken one by one or by the list of each day, its orders are those of its own game; what it asks the AI is no proposal.
#[test]
fn it_plays_its_own_game_beside_a_person() {
    const SEED: u64 = 26301;
    for lists in [false, true] {
        let scratch = tempfile::tempdir().unwrap();
        let Some(mut c) = beside(scratch.path(), SEED, lists) else {
            return;
        };
        let last = turn(&c) + 2;
        let (reasons, n) = play(&mut c, 2);
        assert_eq!(n > 1, lists, "{n} lists");
        let (own, ..) = own_game_of(&sources(), "ours", SEED, last);
        let (mine, own) = (orders(&plain(&record(&c))), orders(&own));
        let same = mine.iter().zip(&own).take_while(|(a, b)| a == b).count();
        assert!(own.len() > 50, "{}", own.len());
        assert_eq!(
            same,
            own.len(),
            "{:?} is not {:?}",
            mine.get(same),
            own.get(same)
        );
        assert!(mine.iter().all(|o| o["action"] != "standard"));
        assert!(
            reasons
                .iter()
                .any(|r| r.contains("fewer men than it needs")),
            "{reasons:?}"
        );
    }
}

/// A No, a day by hand and the word given back: the AI has its morning again, and the game goes on.
#[test]
fn it_begins_its_day_again() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = beside(scratch.path(), 26302, false) else {
        return;
    };
    until_it_asks(&mut c);
    let first = waiting(&c).order.clone();
    yes(&mut c);
    until_it_asks(&mut c);
    if let Some(p) = c.together.as_mut().and_then(|t| t.waiting.as_mut()) {
        p.since -= Duration::from_secs(2);
    }
    c.together_does(Do::No).unwrap();
    until_it_asks(&mut c);
    c.together_does(Do::ByHand).unwrap();
    c.together_does(Do::GoOn).unwrap();
    until_it_asks(&mut c);
    assert_ne!(waiting(&c).order, first, "that is done");
    play(&mut c, 2);
}

/// What only the AI wants has no reason of the program's. The list says once who orders it, a proposal that is asked says it, and
/// while it plays one move of each turn does.
#[test]
fn who_leads_is_said_once() {
    let text = (programs::SOURCES.iter().find(|s| s.0 == "standard")).unwrap();
    assert!(text.1.contains(&format!("\"{}\"", words::STANDARD)));
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = beside(scratch.path(), 26303, true) else {
        return;
    };
    c.stage_w = 1366.;
    assert!(until_the_plan(&mut c));
    let plan = c.plan().unwrap();
    assert!(plan.rows.iter().all(|r| r.why != words::STANDARD));
    assert!(plan.rows.iter().any(|r| !r.why.is_empty()) && plan.standard);
    let says = |c: &Client, what: &str| {
        let lines = card(c);
        lines.iter().filter(|l| l.contains(what)).count()
    };
    let mut draws = Vec::new();
    c.plan_draw(&mut draws);
    let once = (draws.iter())
        .filter(|d| matches!(d, Draw::Words { parts, .. } if parts.iter().any(|p| p.text.contains("the standard AI"))));
    assert_eq!(once.count(), 1);

    press(&mut c, "×");
    c.together_does(Do::OneByOne).unwrap();
    until_it_asks(&mut c);
    for _ in 0..200 {
        if waiting(&c).words.standard {
            break;
        }
        yes(&mut c);
        until_it_asks(&mut c);
    }
    assert!(waiting(&c).words.standard, "nothing that only the AI wants");
    assert_eq!(says(&c, "The standard AI orders it."), 1);

    (c.teller.hurry, c.stops.pace) = (false, teller::Pace::default());
    let begun = turn(&c);
    let_play(&mut c, Span::Always);
    let (mut said, mut works) = (Vec::new(), 0);
    while turn(&c) < begun + 2 {
        if let Some(d) = c.last_deed() {
            // The fix that keeps cities calm gives citizens other work; that is no new production.
            if let Some(h) = &d.heap {
                let work = h.each.iter().filter(|l| l.contains("specialists at work"));
                let work = work.count();
                assert!(work == 0 || work == h.each.len(), "{:?}", h.each);
                assert!(work == 0 || !d.what.contains("production"), "{}", d.what);
                works += work;
            }
            let its = d.lines.iter().any(|l| l.0.starts_with("The standard AI"));
            if its && !said.contains(&(d.turn, d.told)) {
                said.push((d.turn, d.told));
            }
        }
        c.shown_move = None;
        if let Some(t) = &mut c.together {
            t.boxed = t.boxed.map(|b| b - Duration::from_secs(9));
        }
        c.teller.hurry_up();
        send(&mut c, Input::Tick);
    }
    let turns: Vec<i16> = said.iter().map(|s| s.0).collect();
    assert_eq!(turns, [begun, begun + 1]);
    assert!(works > 0, "nobody was given other work");
}
