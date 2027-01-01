use super::*;
use crate::resources::Resources;
use crate::seat::draft::{Answer, Day, Drafted};
use crate::seat::Recorded;

const ROME: &str = "FallRome/ROMFALL.scn";

fn home() -> Option<String> {
    let home = std::env::var("CIVTOT_HOME").ok();
    if home.is_none() {
        eprintln!("skipping: CIVTOT_HOME unset");
    }
    home
}

fn python() -> Vec<std::ffi::OsString> {
    vec!["python3".into()]
}

fn send(c: &mut Client, input: Input) {
    let id = 1 + c.receipts.keys().max().copied().unwrap_or(0);
    c.input(c.revision, id, input).unwrap();
}

fn key(c: &mut Client, key: &str) {
    // A hand is slower than this.
    if let Some(p) = c.together.as_mut().and_then(|t| t.waiting.as_mut()) {
        p.since -= Duration::from_secs(1);
    }
    send(c, Input::Key { key: key.into() });
}

/// The West Romans of The Fall of Rome against the original's AI, with the program or without.
fn rome(scratch: &Path, seed: u64, companion: bool) -> Option<Client> {
    rome_against(scratch, seed, companion, None)
}

/// The same with each other civ's own player.
fn rome_against(
    scratch: &Path,
    seed: u64,
    companion: bool,
    others: Option<&str>,
) -> Option<Client> {
    game_of(scratch, (ROME, 1), seed, companion, others)
}

fn game_of(
    scratch: &Path,
    (scenario, civ): (&str, u8),
    seed: u64,
    companion: bool,
    others: Option<&str>,
) -> Option<Client> {
    let mut c = Client::with_fallback(home()?, scratch.join("saves"), None);
    c.pick_scenario(scenario).unwrap();
    let Some(Modal::ScenarioStart(mut choice)) = c.modal.take() else {
        panic!("no start box");
    };
    choice.civ = choice
        .preflight
        .civs
        .iter()
        .position(|c| c.civ == civ)
        .unwrap();
    assert!(!choice.companion, "nobody, until the person chooses");
    choice.next_companion();
    assert_eq!(choice.policy, AiPolicy::OriginalUnits1);
    choice.companion = companion;
    choice.seats = others.map(|o| engine::lineup::LineUp::parse(o).unwrap());
    c.start_scenario_with(&choice, Some(seed)).unwrap();
    c.stops.whole_way = false;
    c.stops.list_first = false;
    Some(c)
}

/// Lets time pass until something waits for the person; boxes that only tell are closed.
fn until_it_asks(c: &mut Client) {
    for _ in 0..200_000 {
        if c.modal.is_some() && c.view().unwrap().decision.is_none() {
            key(c, "Escape");
            continue;
        }
        let t = c.together.as_ref().expect("the program is gone");
        if t.waiting.is_some() {
            return;
        }
        c.shown_move = None;
        send(c, Input::Tick);
        std::thread::sleep(Duration::from_micros(200));
    }
    panic!("nothing comes: {}", c.status);
}

/// The words that the program's card has.
fn card(c: &Client) -> Vec<String> {
    let mut draws = Vec::new();
    c.program_draw(&mut draws);
    let words = draws.into_iter().filter_map(|d| match d {
        Draw::Words { parts, .. } => Some(parts.into_iter().map(|p| p.text).collect()),
        _ => None,
    });
    words.collect()
}

/// As the person does it: the box, and the digit in it.
fn let_play(c: &mut Client, span: Span) {
    key(c, "Shift+j");
    assert!(matches!(c.modal, Some(Modal::Together(Sheet::Play))));
    let n = Span::ALL.iter().position(|s| *s == span).unwrap();
    key(c, &(n + 1).to_string());
    assert!(c.modal.is_none(), "{}", c.status);
}

fn waiting(c: &Client) -> &Proposal {
    let t = c.together.as_ref().expect("a program");
    t.waiting.as_ref().expect("a proposal")
}

fn yes(c: &mut Client) {
    key(
        c,
        if c.proposes_the_end() {
            "Ctrl+n"
        } else {
            "Enter"
        },
    );
}

fn turn(c: &Client) -> i16 {
    c.view().unwrap().observation.turn
}

fn session(c: &Client) -> &HumanSession {
    &c.loaded.as_ref().unwrap().session
}

fn record(c: &Client) -> Value {
    let k = c.keeper.as_ref().expect("a record");
    serde_json::from_str(&k.record.text(session(c))).unwrap()
}

/// The orders of a record as the program itself has them, without what the record adds.
fn plain(record: &Value) -> Vec<Value> {
    let orders = record["orders"].as_array().unwrap().iter().cloned();
    orders
        .map(|mut o| {
            for key in ["by", "proposal", "instead_of"] {
                o.as_object_mut().unwrap().remove(key);
            }
            o
        })
        .collect()
}

fn files() -> (Resources, crate::resources::ScenarioFiles, String) {
    let home = home().unwrap();
    let (mut r, mut f) = Resources::load_scenario(Path::new(&home), ROME).unwrap();
    r.use_events_of(&mut f, 1);
    let identity = r.scenario_identity();
    (r, f, identity)
}

/// The program's own game, as `examples/seat.rs` plays it, up to the beginning of `last`.
fn own_game(seed: u64, last: i16) -> (Vec<Value>, u64, Vec<String>) {
    let (r, f, identity) = files();
    let mut s = seat::begin(&r, &f, 1, AiPolicy::OriginalUnits1, seed, &identity).unwrap();
    let mut voice = Voice::new(&r, ROME, &f.bytes, 1).unwrap();
    let game = json!({"scenario": ROME, "civ": 1, "seed": seed});
    let link = Link::start_with(&python(), &programs::SOURCES, "rome", &game).unwrap();
    link.say(&voice.hello(&s));
    let hear = |link: &Link| loop {
        match link.hear() {
            Heard::Said(mut said) => {
                // The reason is for a person, and is no part of the order.
                said.as_object_mut().unwrap().remove("why");
                return said;
            }
            Heard::Nothing => std::thread::sleep(Duration::from_micros(100)),
            Heard::Ended(why) => panic!("{why}"),
        }
    };
    let mut orders = Vec::new();
    let settle = |s: &mut HumanSession, voice: &mut Voice, orders: &mut Vec<Value>| {
        let mut told = Vec::new();
        loop {
            while s.phase() == Phase::Opponents {
                s.advance(256);
            }
            told.extend(voice.news(s));
            let Some(asked) = seat::asked(s) else {
                return told;
            };
            let mut q = asked.said(voice, s);
            q["messages"] = json!(std::mem::take(&mut told));
            link.say(&q);
            let a = hear(&link);
            seat::reply(s, &asked, &a).unwrap();
            orders.push(a);
        }
    };
    let told = settle(&mut s, &mut voice, &mut orders);
    let mut first = voice.state(&s, "turn");
    first["messages"] = json!(told);
    link.say(&first);
    loop {
        let a = hear(&link);
        match a["action"].as_str().unwrap() {
            "state" => link.say(&voice.state(&s, "state")),
            "price" => {
                let price = voice.price(&s, &a);
                link.say(&price.unwrap_or_else(|why| refusal(&a, &why, false)));
            }
            action => match seat::order(&mut s, &a) {
                Err(why) => link.say(&refusal(&a, &why, false)),
                Ok(done) => {
                    orders.push(a.clone());
                    let told = settle(&mut s, &mut voice, &mut orders);
                    link.say(&voice.result(&s, &a, done.as_ref(), told));
                    if action == "end_turn" {
                        if s.view().observation.turn == last {
                            return (orders, s.board(), link.told.borrow().clone());
                        }
                        link.say(&voice.state(&s, "turn"));
                    }
                }
            },
        }
    }
}

/// Gives a record to a new game and has it end where the record stops.
fn replayed(text: &str) -> u64 {
    let mut recorded = Recorded::parse(text).unwrap();
    let (r, f, identity) = files();
    let mut s = recorded.begin(&r, &f, 1, &identity).unwrap();
    while recorded.step(&mut s).unwrap() {}
    assert!(!recorded.unfinished());
    s.board()
}

fn hex(v: &Value) -> u64 {
    u64::from_str_radix(v.as_str().unwrap(), 16).unwrap()
}

#[test]
fn a_game_in_which_every_proposal_is_taken_is_the_programs_own() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26201, true) else {
        return;
    };
    let last = turn(&c) + 2;
    while turn(&c) < last {
        until_it_asks(&mut c);
        if turn(&c) == last {
            break;
        }
        yes(&mut c);
        assert!(
            !c.status.starts_with("The game does not take"),
            "what the game refuses is no proposal: {}",
            c.status
        );
        while c.view().unwrap().phase == Phase::Opponents {
            c.shown_move = None;
            send(&mut c, Input::Tick);
        }
    }
    // What came of the last order is told with the next tick, but first what the cities' work asks as the turn begins.
    until_it_asks(&mut c);
    while waiting(&c).asked.is_some() {
        yes(&mut c);
        until_it_asks(&mut c);
    }
    let record = record(&c);
    let (orders, board, told) = own_game(26201, last);
    // It hears the very same, word for word, but for the first two lines: its own text, and who sits where.
    let heard = c.together.as_ref().unwrap().link.told.borrow();
    assert!(told.len() > 100, "{}", told.len());
    assert!(heard.len() >= told.len(), "{} {}", heard.len(), told.len());
    for (n, (here, there)) in heard.iter().zip(&told).enumerate().skip(2) {
        assert!(here == there, "line {n}: {here:.400}\nis not {there:.400}");
    }
    let mine = plain(&record);
    let same = mine.iter().zip(&orders).take_while(|(a, b)| a == b).count();
    assert!(orders.len() > 100, "{}", orders.len());
    assert_eq!(
        (same, mine.len()),
        (orders.len(), orders.len()),
        "{:?} is not {:?}",
        mine.get(same),
        orders.get(same)
    );
    assert_eq!(session(&c).board(), board);
    assert!(record["orders"]
        .as_array()
        .unwrap()
        .iter()
        .all(|o| o["by"] == "program" && o["proposal"].is_u64()));
    assert_eq!(replayed(&record.to_string()), board);
}

/// Each sale and most marches come with the program's reason, for the person's eyes alone.
#[test]
fn a_proposal_says_why() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26210, true) else {
        return;
    };
    let (mut sales, mut marches, mut of_them) = (0, 0, 0);
    loop {
        until_it_asks(&mut c);
        let p = waiting(&c);
        assert!(p.order.get("why").is_none());
        let (action, said) = (p.order["action"].as_str(), !p.words.why.is_empty());
        match action {
            Some("sell") => {
                assert!(said, "a sale without a reason");
                let words = card(&c);
                let first = waiting(&c).words.why.split(' ').next().unwrap().to_string();
                assert!(words.iter().any(|w| w.starts_with(&first)), "{words:?}");
                sales += 1;
            }
            Some("move") => (marches, of_them) = (marches + 1, of_them + usize::from(said)),
            Some("end_turn") => break,
            _ => {}
        }
        yes(&mut c);
    }
    assert!(
        sales > 10 && of_them * 4 > marches * 3,
        "{sales} {of_them} {marches}"
    );
    assert!(!record(&c).to_string().contains("\"why\""));
    assert_eq!(words::reason(Some(&json!(" a\u{7} \n b "))), "a b");
    assert_eq!(words::reason(Some(&json!("x".repeat(999)))).len(), 160);
    assert_eq!(words::reason(Some(&json!(3))), "");
}

/// The same to the scenario's end, against the record that `judge.py --orders` has written of the program's own game:
/// TOTENGINE_OWN_GAME=rome-26104.orders cargo test --release -p totui --lib -- --ignored a_whole_game
#[test]
#[ignore = "minutes, and needs a record of the program's own game"]
fn a_whole_game_of_proposals_is_the_programs_own() {
    let own = std::env::var("TOTENGINE_OWN_GAME").expect("TOTENGINE_OWN_GAME");
    let own: Value = serde_json::from_str(&std::fs::read_to_string(own).unwrap()).unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let seat = (
        own["scenario"].as_str().unwrap(),
        own["civ"].as_u64().unwrap() as u8,
    );
    let seed = own["seed"].as_u64().unwrap();
    let mut c = game_of(scratch.path(), seat, seed, true, None).unwrap();
    // Asked at every order, as if the person said yes each time; the boxes that only tell are closed.
    let mut asked = 0;
    while session(&c).deadline().is_none() && session(&c).phase() != Phase::GameOver {
        c.shown_move = None;
        if c.modal.is_some() {
            key(&mut c, "Escape");
        } else if c.together.as_ref().is_some_and(|t| t.waiting.is_some()) {
            asked += 1;
            yes(&mut c);
        } else {
            send(&mut c, Input::Tick);
        }
    }
    let record = record(&c);
    // `seat.py` has an answer before the order that brought the question, and this record after it; every reader takes the
    // two apart.
    let apart = |orders: Vec<Value>| -> (Vec<Value>, Vec<Value>) {
        orders.into_iter().partition(|o| o["action"].is_string())
    };
    let mine = plain(&record);
    let theirs = own["orders"].as_array().unwrap().clone();
    assert_eq!(mine.len(), theirs.len());
    let (a, b) = (apart(mine.clone()), apart(theirs));
    for (which, mine, theirs) in [("orders", a.0, b.0), ("answers", a.1, b.1)] {
        let same = mine.iter().zip(&theirs).take_while(|(a, b)| a == b);
        let same = same.count();
        eprintln!("{which}: {same} of {} the same", theirs.len());
        assert_eq!(same, theirs.len(), "{which}");
    }
    assert_eq!(record["board"], own["board"]);
    assert_eq!(asked, mine.len());
    // It has been written, and its place is told once the last boxes are read.
    let path = c.keeper.as_ref().unwrap().path.clone();
    let written: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(written["board"], own["board"]);
    let ended = mine.iter().filter(|o| o["action"] == "end_turn").count();
    let turns = written["together"]["turns"].as_array().unwrap().len();
    assert!([ended, ended + 1].contains(&turns), "{turns} {ended}");
    let mut boxes = Vec::new();
    for _ in 0..5000 {
        if let Some(Modal::Notice { title, lines }) = &c.modal {
            boxes.push((*title, lines.concat()));
        }
        if boxes
            .last()
            .is_some_and(|b| b.0 == "The record of this game")
        {
            break;
        }
        if c.modal.is_some() {
            key(&mut c, "Escape");
        } else {
            // The others' last moves are still under way.
            c.shown_move = None;
            send(&mut c, Input::Tick);
        }
    }
    let told = boxes.iter().find(|b| b.0 == "The record of this game");
    let told = told.unwrap_or_else(|| panic!("{boxes:?}"));
    assert!(told.1.contains(path.to_str().unwrap()), "{told:?}");
    let shares = format!("gave {} orders", mine.len());
    assert!(told.1.contains(&shares), "{told:?}");
}

/// No, by hand, back again, a save in the middle and a new beginning from it; and the record of it all is played again.
#[test]
fn the_word_goes_to_and_fro() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26202, true) else {
        return;
    };
    until_it_asks(&mut c);
    // Its ticks are not counted among the inputs, of which a client takes only so many.
    let inputs = c.receipts.len();
    // A proposal is only looked at: board, log and dice stay.
    let before = session(&c).checkpoint("");
    for _ in 0..3 {
        let _ = c.frame();
        send(&mut c, Input::Tick);
    }
    assert_eq!(session(&c).checkpoint(""), before);
    assert_eq!(c.receipts.len(), inputs);

    // To the first step of a unit.
    let is_a_step = |c: &Client| waiting(c).order["action"] == "move";
    while !is_a_step(&c) {
        yes(&mut c);
        until_it_asks(&mut c);
    }
    let refused = waiting(&c).order["unit"].clone();
    let number = waiting(&c).number;
    let day = turn(&c);
    key(&mut c, "n");
    assert!(c.status.starts_with("No."), "{}", c.status);
    assert_eq!(
        session(&c).checkpoint("").len(),
        session(&c).checkpoint("").len()
    );
    // It leaves the unit alone for the day, also after the person has played.
    for round in 0..40 {
        until_it_asks(&mut c);
        assert_ne!(waiting(&c).order["unit"], refused, "round {round}");
        if round == 10 {
            key(&mut c, "Escape");
            assert!(!c.program_leads() && c.together.is_some());
            let unit = c.ready_units(&c.view().unwrap())[0];
            c.active = Some(unit);
            c.moving = true;
            key(&mut c, " ");
            key(&mut c, "j");
            assert!(c.program_leads(), "{}", c.status);
            continue;
        }
        if c.proposes_the_end() {
            break;
        }
        yes(&mut c);
    }
    assert_eq!(turn(&c), day);
    let r = record(&c);
    let refused_ones = r["together"]["refused"].as_array().unwrap();
    assert_eq!(refused_ones[0]["proposal"], number);
    assert_eq!(
        (&refused_ones[0]["answer"], &refused_ones[0]["unit"]),
        (&json!("no"), &refused)
    );
    assert_eq!(refused_ones[1]["answer"], "by hand");
    let skipped = r["orders"]
        .as_array()
        .unwrap()
        .iter()
        .find(|o| o["by"] == "person");
    let skipped = skipped.expect("the person's own order");
    assert_eq!(skipped["action"], "skip");
    assert_eq!(skipped["instead_of"], refused_ones[1]["proposal"]);

    // An ordinary order, given while a proposal stands there, is the person's word.
    until_it_asks(&mut c);
    let unit = c.ready_units(&c.view().unwrap())[0];
    c.active = Some(unit);
    key(&mut c, " ");
    assert!(!c.program_leads(), "{}", c.status);

    let r = record(&c);
    let left = r["together"]["refused"].as_array().unwrap().last().unwrap();
    let given = r["orders"].as_array().unwrap().last().unwrap();
    assert_eq!(
        (&left["answer"], &given["action"]),
        (&json!("by hand"), &json!("skip"))
    );
    assert_eq!(given["instead_of"], left["proposal"]);

    // The word is taken while the program thinks: the order it gives meanwhile is void, and only the new day counts.
    key(&mut c, "j");
    until_it_asks(&mut c);
    yes(&mut c);
    // It hears what came of the order, and nobody has listened to it yet.
    assert!(c.program_goes());
    assert!(c.together.as_ref().unwrap().waiting.is_none());
    key(&mut c, "Escape");
    std::thread::sleep(Duration::from_millis(800));
    key(&mut c, "j");
    for _ in 0..3 {
        until_it_asks(&mut c);
        yes(&mut c);
    }
    until_it_asks(&mut c);
    let unit = c.ready_units(&c.view().unwrap())[0];
    c.active = Some(unit);
    key(&mut c, " ");
    assert!(!c.program_leads(), "{}", c.status);

    // A remark, and a save.
    key(&mut c, "y");
    c.entry = "never leave Roma empty".into();
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    let kept = record(&c);
    assert_eq!(
        kept["together"]["remarks"][0]["text"],
        "never leave Roma empty"
    );
    assert_eq!(kept["together"]["remarks"][0]["turn"], day);
    let (path, board) = (c.keeper.as_ref().unwrap().path.clone(), session(&c).board());
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(hex(&kept["position"]), board);
    assert_eq!(replayed(&text), board);
    c.action(Action::Save).unwrap();
    c.entry = "middle".into();
    c.action(Action::Accept).unwrap();

    c.action(Action::Load).unwrap();
    c.entry = "middle".into();
    c.action(Action::Accept).unwrap();
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(c.together.is_none(), "a loaded game begins without it");
    let again = record(&c);
    assert_eq!(again["orders"], kept["orders"]);
    assert_eq!(again["together"]["refused"], kept["together"]["refused"]);
    assert_eq!(again["together"]["remarks"], kept["together"]["remarks"]);
    assert_eq!(c.keeper.as_ref().unwrap().path, path);

    // The program takes up a day that has half gone, without any memory.
    if c.modal.is_some() {
        key(&mut c, "Escape");
    }
    key(&mut c, "j");
    while turn(&c) < day + 2 {
        until_it_asks(&mut c);
        yes(&mut c);
        while c.view().unwrap().phase == Phase::Opponents {
            c.shown_move = None;
            send(&mut c, Input::Tick);
        }
    }
    let end = record(&c);
    assert_eq!(replayed(&end.to_string()), session(&c).board());

    // The save again: the game goes another way now, and the first record stays as it is.
    c.program_off(String::new());
    c.keep_the_record();
    c.action(Action::Load).unwrap();
    c.entry = "middle".into();
    c.action(Action::Accept).unwrap();
    assert_ne!(c.keeper.as_ref().unwrap().path, path);
    assert_eq!(record(&c)["orders"], kept["orders"]);
    let first = std::fs::read_to_string(&path).unwrap();
    assert!(first.len() > text.len());

    // And its own way it goes on after loading, though the first file has as many orders and more.
    while c.modal.is_some() {
        key(&mut c, "Escape");
    }
    let older = record(&c).to_string();
    for _ in 0..3 {
        let unit = c.ready_units(&c.view().unwrap())[0];
        c.active = Some(unit);
        c.order(Command::Fortify { unit }).unwrap();
        c.heed_the_person();
    }
    let (second, mine) = (c.keeper.as_ref().unwrap().path.clone(), record(&c));
    c.action(Action::Save).unwrap();
    c.entry = "other".into();
    c.action(Action::Accept).unwrap();
    c.action(Action::Load).unwrap();
    c.entry = "other".into();
    c.action(Action::Accept).unwrap();
    assert_eq!(record(&c)["orders"], mine["orders"]);
    assert_eq!(c.keeper.as_ref().unwrap().path, second);
    // Where the file has less than the game, the game itself tells the rest.
    std::fs::write(&second, older).unwrap();
    c.take_up_the_record();
    assert_eq!(record(&c)["orders"], mine["orders"]);
}

/// It plays on until something matters, and any key stops it without doing anything else.
#[test]
fn it_plays_on_until_something_matters() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26203, true) else {
        return;
    };
    // Everything stops it, as the person has it in the box.
    for m in Matter::ALL {
        if !c.stops.stops(m) {
            c.stops.flip(m);
        }
    }
    until_it_asks(&mut c);
    let day = turn(&c);
    let_play(&mut c, Span::Important);
    until_it_asks(&mut c);
    // It has stopped on its first day already, for what stands there now.
    let matters: Vec<_> = waiting(&c).words.matters.iter().copied().collect();
    assert_eq!(turn(&c), day);
    assert!(matters.iter().any(|m| c.stops.stops(*m)), "{matters:?}");
    assert_eq!(c.together.as_ref().unwrap().mode, Mode::Asks);
    // Nothing stops it any more: it goes through the turns.
    for m in Matter::ALL {
        if c.stops.stops(m) {
            c.stops.flip(m);
        }
    }
    let day = turn(&c);
    let_play(&mut c, Span::Important);
    for _ in 0..100_000 {
        if turn(&c) > day {
            break;
        }
        if c.modal.is_some() {
            key(&mut c, "Escape");
        }
        c.shown_move = None;
        send(&mut c, Input::Tick);
    }
    assert!(turn(&c) > day);
    while !c.program_plays_on() || c.modal.is_some() || c.view().unwrap().phase != Phase::Human {
        if c.modal.is_some() {
            key(&mut c, "Escape");
        }
        c.shown_move = None;
        send(&mut c, Input::Tick);
    }
    let inputs = session(&c).inputs();
    // By itself J would take the word from it.
    key(&mut c, "j");
    assert!(!c.program_plays_on() && c.program_leads());
    assert_eq!(session(&c).inputs(), inputs, "the key has only stopped it");
}

/// Who has the end of the turn stop it is asked at each. Nobody has to choose: from the start the fate of the cities, war and
/// peace are important. Of the form before that only the other choices are taken up, and of an older one nothing.
#[test]
fn the_end_of_the_turn_stops_it() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26208, true) else {
        return;
    };
    let important = [Matter::Treaty, Matter::Threat, Matter::CityLost];
    for m in Matter::ALL {
        assert_eq!(c.stops.stops(m), important.contains(&m), "{m:?}");
        if c.stops.stops(m) != (m == Matter::EndOfTurn) {
            c.stops.flip(m);
        }
    }
    until_it_asks(&mut c);
    let day = turn(&c);
    let_play(&mut c, Span::Important);
    until_it_asks(&mut c);
    assert!(c.proposes_the_end() && !c.program_plays_on());
    assert_eq!(turn(&c), day);

    let kept: Value = serde_json::to_value(&c.stops).unwrap();
    let read = |v: &Value| {
        let saves = scratch.path().join("other/saves");
        std::fs::create_dir_all(&saves).unwrap();
        std::fs::write(saves.with_file_name("together.json"), v.to_string()).unwrap();
        std::fs::write(saves.join("together.json"), v.to_string()).unwrap();
        Client::with_fallback(home().unwrap(), saves, None).stops
    };
    assert!(read(&kept).stops(Matter::EndOfTurn) && !read(&kept).stops(Matter::Treaty));
    let mut old = kept;
    old["form"] = json!(2);
    old["never_sell"] = json!(true);
    for key in ["span", "speed"] {
        old.as_object_mut().unwrap().remove(key);
    }
    let before = read(&old);
    assert!(!before.stops(Matter::EndOfTurn) && before.stops(Matter::Treaty));
    assert!(before.never_sell && before.span == Span::Important);
    for form in [json!(1), Value::Null] {
        old["form"] = form;
        let none = read(&old);
        assert!(!none.never_sell && none.stops(Matter::Treaty));
    }
}

/// One yes for all sales of the turn: for no other sort, and not after a No nor on the next turn.
#[test]
fn a_yes_to_all_of_a_sort_is_for_that_and_for_today() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26203, true) else {
        return;
    };
    let is = |c: &Client, action: &str| waiting(c).order["action"] == action;
    let of = |c: &Client, action: &str| {
        let record = record(c);
        let orders = record["orders"].as_array().unwrap();
        orders.iter().filter(|o| o["action"] == action).count()
    };
    let to_a_sale = |c: &mut Client| loop {
        until_it_asks(c);
        if is(c, "sell") || c.proposes_the_end() {
            break;
        }
        yes(c);
    };
    to_a_sale(&mut c);
    assert!(is(&c, "sell"));
    // A No takes the word back.
    key(&mut c, "Shift+y");
    until_it_asks(&mut c);
    assert!(!is(&c, "sell"), "all sales go through");
    let sold = of(&c, "sell");
    assert!(sold > 1, "{sold}");
    assert!(!c.together.as_ref().unwrap().today.is_empty());
    assert_eq!(c.together.as_ref().unwrap().mode, Mode::Asks);
    key(&mut c, "n");
    assert!(c.together.as_ref().unwrap().today.is_empty());

    // Each other order is asked for, and at an attack the key is nothing more than a yes.
    let day = turn(&c);
    let mut asked = 0;
    loop {
        until_it_asks(&mut c);
        if c.proposes_the_end() {
            break;
        }
        asked += 1;
        let sort = waiting(&c).sort();
        let grave = waiting(&c).words.matters.iter().any(|m| {
            !matches!(
                m,
                Matter::Sale | Matter::Purchase | Matter::Realm | Matter::Question
            )
        });
        assert!(!(grave && sort.is_some()));
        let before = c.together.as_ref().unwrap().today.clone();
        assert!(
            sort.is_none_or(|s| !before.contains(&(day, s))),
            "{sort:?} asks again"
        );
        key(&mut c, "Shift+y");
        if sort.is_none() {
            assert_eq!(c.together.as_ref().unwrap().today, before);
        }
    }
    assert!(asked > 5, "{asked}");
    assert_eq!(turn(&c), day);
    assert!(!c.together.as_ref().unwrap().today.is_empty());
    yes(&mut c);
    until_it_asks(&mut c);
    assert!(turn(&c) > day);
    // On the new day the same sorts are asked for again.
    let today = &c.together.as_ref().unwrap().today;
    let yesterday: Vec<_> = today.iter().map(|(_, sort)| *sort).collect();
    let mut again = 0;
    while !c.proposes_the_end() {
        let sort = waiting(&c).sort();
        again += usize::from(sort.is_some_and(|s| yesterday.contains(&s)));
        yes(&mut c);
        until_it_asks(&mut c);
    }
    assert!(again > 0, "{yesterday:?}");
}

/// The first day drafted for a game that somebody has meddled with, and all that the program was told.
fn drafted(
    seed: u64,
    meddle: impl FnOnce(&mut engine::WorldState, &engine::player::Observation),
) -> (Vec<Drafted>, Vec<String>) {
    let scratch = tempfile::tempdir().unwrap();
    let mut c = rome(scratch.path(), seed, false).unwrap();
    while c.modal.is_some() {
        key(&mut c, "Escape");
    }
    let l = c.loaded.as_mut().unwrap();
    let seen = l.session.view().observation;
    l.session.edit_world_for_tests(|w, _| meddle(w, &seen));
    let bytes = l.scenario_snapshot.as_ref().unwrap();
    let mut voice = Voice::new(&l.resources, ROME, bytes, 1).unwrap();
    let game = json!({"scenario": ROME, "civ": 1, "seed": 1});
    let link = Link::start_with(&python(), &programs::SOURCES, "rome", &game).unwrap();
    let s = &l.session;
    let before = (s.board(), s.inputs());
    link.say(&voice.hello(s));
    let mut day = Day::begin(s, &voice).unwrap();
    link.say(&day.morning());
    loop {
        let mut said = match link.hear() {
            Heard::Said(said) => said,
            Heard::Nothing => {
                std::thread::sleep(Duration::from_micros(100));
                continue;
            }
            Heard::Ended(why) => panic!("{why}"),
        };
        let why = said.as_object_mut().unwrap().remove("why");
        match day.hear(&said, words::reason(why.as_ref())) {
            Answer::Say(answer) => link.say(&answer),
            Answer::Over => break,
        }
    }
    assert_eq!((s.board(), s.inputs()), before, "the game has none of it");
    let told = link.told.borrow().clone();
    (day.orders, told)
}

/// What the person does not see makes no difference to a plan, nor to a single word that the program hears: neither who
/// stands in the fog, nor what the others have in their cities and coffers, nor how the dice will fall.
#[test]
fn a_plan_gives_nothing_away() {
    if home().is_none() {
        return;
    }
    let seed = 26212;
    let (plan, told) = drafted(seed, |_, _| ());
    assert!(plan.len() > 100, "{}", plan.len());
    let open: BTreeSet<_> = plan.iter().filter_map(|o| o.open).collect();
    assert!(open.contains(&engine::human::Unknown::Sight), "{open:?}");
    let same = |other: (Vec<Drafted>, Vec<String>), what: &str| {
        for (n, (a, b)) in told.iter().zip(&other.1).enumerate() {
            assert!(a == b, "{what}, line {n}: {a:.300}\nis not {b:.300}");
        }
        assert_eq!(plan, other.0, "{what}");
    };
    let mut hidden = 0;
    let fog = drafted(seed, |w, seen| {
        // Whoever is out of sight is another one at the side of our lands, out of sight as well.
        let ours: Vec<_> = (w.units.iter())
            .filter(|u| u.id != 0 && u.owner == 1)
            .map(|u| (u.x, u.y))
            .chain(
                (w.cities.iter())
                    .filter(|c| c.owner & 15 == 1)
                    .map(|c| (c.x, c.y)),
            )
            .collect();
        let far = |x: u16, y: u16| {
            let away = |o: &(u16, u16)| (x.abs_diff(o.0) + y.abs_diff(o.1)) / 2;
            ours.iter().map(away).min().unwrap()
        };
        let mut rim: Vec<(u16, u16)> = (0..w.map.stored_h as u16)
            .flat_map(|y| (0..w.map.stored_w as u16).map(move |x| (x * 2 + y % 2, y)))
            .filter(|&(x, y)| (4..=5).contains(&far(x, y)))
            .filter(|&(x, y)| !seen.units.iter().any(|u| (u.x, u.y) == (x, y)))
            .filter(|&(x, y)| !w.cities.iter().any(|c| (c.x, c.y) == (x, y)))
            .collect();
        for slot in 0..w.units.len() {
            let u = &w.units[slot];
            if u.id == 0 || u.owner == 1 || seen.units.iter().any(|s| s.index == slot) {
                continue;
            }
            let Some(at) = rim.pop() else { break };
            let u = &mut w.units[slot];
            (u.x, u.y, u.stack_pos, u.damage, u.veteran) = (at.0, at.1, 0, 0, true);
            hidden += 1;
        }
    });
    assert!(hidden > 20, "{hidden}");
    same(fog, "who stands in the fog");
    let secrets = drafted(seed, |w, _| {
        for c in w.cities.iter_mut().filter(|c| c.owner & 15 != 1) {
            c.buildings = [0xff, 0x01, 0, 0, 0];
            c.building = 3;
            (c.shield_box, c.food_box) = (c.shield_box + 7, 3);
        }
        for civ in [0, 2, 3, 4, 5, 6, 7] {
            w.treasury[civ] += 5000;
        }
    });
    same(secrets, "what the others have");
    let dice = drafted(seed, |w, _| {
        w.rng = engine::rng::Lcg64::new(99);
        w.combat_rng = engine::combat::CrtRand::new(99);
    });
    same(dice, "other dice");
}

/// A No ends the yes to all, and the next order of that sort says so, once.
#[test]
fn it_says_why_it_asks_again() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26211, true) else {
        return;
    };
    let said = |c: &Client| {
        let words = c.together.as_ref().unwrap().stopped.clone();
        words.is_some_and(|w| w.contains("ended the yes to all production"))
    };
    let builds = |c: &Client| waiting(c).sort() == Some(Sort::Production);
    let mut told = Vec::new();
    let (mut given, mut refused) = (false, false);
    loop {
        until_it_asks(&mut c);
        if c.proposes_the_end() {
            break;
        }
        if refused && builds(&c) {
            told.push(said(&c));
        } else {
            assert!(!said(&c));
        }
        if !given && builds(&c) {
            key(&mut c, "Shift+y");
            given = true;
        } else if given && !refused {
            key(&mut c, "n");
            refused = true;
        } else {
            yes(&mut c);
        }
    }
    assert!(told.len() > 1 && told[0], "{told:?}");
    assert!(!told[1..].contains(&true), "{told:?}");
}

/// However the client ends, what the person has said and ordered is in the file.
#[test]
fn the_file_has_everything_at_any_time() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26209, true) else {
        return;
    };
    let filed = |c: &Client| {
        let k = c.keeper.as_ref().unwrap();
        std::fs::read_to_string(&k.path).unwrap_or_default()
    };
    let same = |c: &Client, what: &str| {
        let text = c.keeper.as_ref().unwrap().record.text(session(c));
        assert_eq!(filed(c), text, "{what}");
    };
    until_it_asks(&mut c);
    assert_eq!(filed(&c), "", "no order, no file");
    for n in 0..12 {
        yes(&mut c);
        same(&c, "a yes");
        until_it_asks(&mut c);
        if n % 4 == 3 && !c.proposes_the_end() {
            key(&mut c, "n");
            same(&c, "a no");
            until_it_asks(&mut c);
        }
    }
    key(&mut c, "Escape");
    let v = c.view().unwrap();
    let unit = c.ready_units(&v)[0];
    (c.active, c.moving) = (Some(unit), true);
    let before = filed(&c);
    key(&mut c, " ");
    assert_ne!(filed(&c), before);
    same(&c, "by hand");
    // The turn is ended by hand, and nothing comes after: all before it is there, and it is played again.
    let before = filed(&c);
    key(&mut c, "Ctrl+n");
    while c.modal.is_some() && c.view().unwrap().phase == Phase::Human {
        key(&mut c, "Enter");
    }
    assert_eq!(c.view().unwrap().phase, Phase::Opponents);
    assert!(filed(&c).len() >= before.len());
    replayed(&filed(&c));

    // While it plays on without asking, the file follows once a second.
    while c.view().unwrap().phase != Phase::Human || c.modal.is_some() {
        if c.modal.is_some() {
            key(&mut c, "Escape");
        }
        c.shown_move = None;
        send(&mut c, Input::Tick);
    }
    let_play(&mut c, Span::Always);
    let (mut last, mut writes, begun) = (filed(&c), 0, Instant::now());
    while begun.elapsed() < Duration::from_secs(4) {
        if c.modal.is_some() {
            key(&mut c, "Escape");
        }
        c.shown_move = None;
        send(&mut c, Input::Tick);
        let now = filed(&c);
        if now != last {
            (last, writes) = (now, writes + 1);
        }
    }
    assert!(writes > 0);
}

#[test]
fn enter_never_ends_the_turn_beside_a_program() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26204, true) else {
        return;
    };
    until_it_asks(&mut c);
    while !c.proposes_the_end() {
        yes(&mut c);
        until_it_asks(&mut c);
    }
    let day = turn(&c);
    for _ in 0..3 {
        key(&mut c, "Enter");
        assert_eq!((turn(&c), c.view().unwrap().phase), (day, Phase::Human));
        assert!(c.proposes_the_end());
    }
    // With the button of the band under the frame of the keys as well.
    let end = c
        .buttons()
        .iter()
        .position(|b| matches!(b.action, Action::End));
    if let Some(end) = end {
        (c.focus_button, c.tabbed) = (end, true);
        key(&mut c, "Enter");
        assert_eq!(c.view().unwrap().phase, Phase::Human);
    }
    key(&mut c, "n");
    assert!(!c.program_leads(), "No to the end of the turn is: I play");
    key(&mut c, "Enter");
    assert_eq!(
        c.view().unwrap().phase,
        Phase::Human,
        "nor when the person plays"
    );
}

const HANGS: &str = "import sys, time\ndef main(module):\n    time.sleep(600)\n";
const CRASHES: &str = "def main(module):\n    raise ValueError('lost')\n";
const RAVES: &str = "def main(module):\n    print('hello')\n";
const PLAYER: &str = "PLAYER = None\n";

/// Puts a program of this text beside the person.
fn sit(c: &mut Client, beside: &str) {
    let program = programs::beside(ROME, 1).unwrap();
    let sources = [("beside", beside), ("rome", PLAYER)];
    let link = Link::start_with(&python(), &sources, "rome", &json!({})).unwrap();
    let l = c.loaded.as_ref().unwrap();
    let voice = Voice::new(&l.resources, ROME, l.scenario_snapshot.as_ref().unwrap(), 1).unwrap();
    c.sit_down(program, link, voice);
}

#[test]
fn a_program_that_fails_is_ended_and_the_game_goes_on() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26205, false) else {
        return;
    };
    assert!(c.together.is_none());
    while c.modal.is_some() {
        key(&mut c, "Escape");
    }
    for (text, says) in [
        (HANGS, "has said nothing for"),
        (CRASHES, "ValueError: lost"),
        (RAVES, "has stopped"),
    ] {
        sit(&mut c, text);
        c.together.as_mut().unwrap().patience = Duration::from_millis(400);
        let begun = Instant::now();
        while c.together.is_some() {
            let tick = Instant::now();
            send(&mut c, Input::Tick);
            assert!(tick.elapsed() < Duration::from_secs(2), "the window waits");
            assert!(begun.elapsed() < Duration::from_secs(20), "{says}");
            std::thread::sleep(Duration::from_millis(5));
        }
        let Some(Modal::Notice { lines, .. }) = &c.modal else {
            panic!("no word about it: {}", c.status);
        };
        let said = lines.join(" ");
        assert!(said.contains(says) && said.contains("by hand"), "{said}");
        key(&mut c, "Escape");
        // The game is the person's.
        let unit = c.ready_units(&c.view().unwrap())[0];
        c.active = Some(unit);
        let before = session(&c).inputs();
        key(&mut c, " ");
        assert!(session(&c).inputs() > before);
    }
    let none = Link::start_with(
        &["no-such-python".into()],
        &programs::SOURCES,
        "rome",
        &json!({}),
    );
    assert!(none.is_err_and(|why| why.contains("Python 3 is not installed")));
}

/// What stands in the fog changes nothing of what the program is told.
#[test]
fn the_fog_is_told_to_nobody() {
    if home().is_none() {
        return;
    }
    let told = |change: bool| {
        let (r, f, identity) = files();
        let mut s = seat::begin(&r, &f, 1, AiPolicy::OriginalUnits1, 7, &identity).unwrap();
        let seen: Vec<usize> = s.view().observation.units.iter().map(|u| u.index).collect();
        let cities: Vec<usize> = s
            .view()
            .observation
            .cities
            .iter()
            .map(|c| c.index)
            .collect();
        let mut changed = 0;
        if change {
            s.edit_world_for_tests(|w, _| {
                for (i, u) in w.units.iter_mut().enumerate() {
                    if u.id != 0 && u.owner != 1 && !seen.contains(&i) {
                        u.type_id = 5;
                        u.veteran = !u.veteran;
                        changed += 1;
                    }
                }
                for (i, c) in w.cities.iter_mut().enumerate() {
                    if c.city_id != 0 && c.owner & 15 != 1 && !cities.contains(&i) {
                        c.size += 3;
                        changed += 1;
                    }
                }
            });
            assert!(changed > 50, "{changed}");
        }
        let mut voice = Voice::new(&r, ROME, &f.bytes, 1).unwrap();
        let hello = voice.hello(&s);
        let news = voice.news(&s);
        (hello, voice.state(&s, "turn"), news, s.board())
    };
    let (a, b) = (told(false), told(true));
    assert_ne!(a.3, b.3, "the boards differ");
    assert!(a.0 == b.0, "hello");
    assert!(a.1 == b.1, "turn");
    assert!(a.2 == b.2, "news");
}

/// Without a program the record is there as well, with whatever a person orders, and is played again.
#[test]
fn a_game_by_hand_is_recorded() {
    let scratch = tempfile::tempdir().unwrap();
    let others = "original-units-1,3=builtin-1";
    let Some(mut c) = rome_against(scratch.path(), 26206, false, Some(others)) else {
        return;
    };
    let mut done = 0;
    for _ in 0..4000 {
        if c.view().unwrap().phase == Phase::Opponents {
            c.shown_move = None;
            send(&mut c, Input::Tick);
            continue;
        }
        if c.modal.is_some() {
            // Whatever is asked gets the first answer that the box has.
            let asked = c.view().unwrap().decision.is_some()
                || c.long_move().is_some()
                || matches!(c.modal, Some(Modal::Confirm { .. }));
            key(&mut c, if asked { "Enter" } else { "Escape" });
            if asked && c.modal.is_some() {
                key(&mut c, "Escape");
            }
            continue;
        }
        let v = c.view().unwrap();
        if v.observation.turn >= 3 {
            break;
        }
        let ready = c.ready_units(&v);
        let Some(unit) = ready.first().copied() else {
            key(&mut c, "Ctrl+n");
            continue;
        };
        c.active = Some(unit);
        c.moving = true;
        done += 1;
        match done % 9 {
            0 => key(&mut c, "f"),
            1 => key(&mut c, "s"),
            2..=4 => {
                let at = c.stands_at(unit.slot).unwrap();
                key(&mut c, ["1", "3", "6", "7", "9"][done % 5]);
                if c.stands_at(unit.slot) == Some(at) && c.modal.is_none() {
                    key(&mut c, " ");
                }
            }
            5 => {
                let at = c.stands_at(unit.slot).unwrap();
                let cities = &c.view().unwrap().observation.cities;
                let to = cities
                    .iter()
                    .map(|c| (c.x, c.y))
                    .find(|t| *t != at)
                    .unwrap();
                if c.order(Command::GoTo { unit, to }).is_err() {
                    key(&mut c, " ");
                }
                c.heed_the_person();
            }
            6 => {
                let (city, items) = v.production_choices[done % 7].clone();
                let now = v.observation.cities.iter().find(|c| c.index == city.slot);
                let now = now.and_then(|c| c.building);
                let item = *items.iter().find(|i| Some(**i) != now).unwrap();
                c.order(Command::Production { city, item }).unwrap();
                let _ = c.order(Command::CloseProduction { city });
                let _ = c.order(Command::Goal { advance: None });
                key(&mut c, " ");
            }
            _ => key(&mut c, " "),
        }
    }
    let record = record(&c);
    let orders = record["orders"].as_array().unwrap();
    assert!(orders.iter().all(|o| o["by"] == "person"));
    assert_eq!(record["policy"], others);
    let has = |action: &str| orders.iter().any(|o| o["action"] == action);
    for action in [
        "move",
        "goto",
        "fortify",
        "sentry",
        "skip",
        "end_turn",
        "ask_long_moves",
        "build",
    ] {
        assert!(
            has(action),
            "{action}: {done} {} {}",
            orders.len(),
            c.status
        );
    }
    assert!(turn(&c) >= 3);
    assert_eq!(replayed(&record.to_string()), session(&c).board());
    // No name of the installation's is in it.
    let text = record.to_string();
    for name in ["Legion", "Diplomat", "Roma\"", "Huns", "Temple"] {
        assert!(!text.contains(name), "{name}");
    }
}

/// Lets time pass until the list stands open, or something waits for the person.
fn until_the_plan(c: &mut Client) -> bool {
    for _ in 0..200_000 {
        if c.modal.is_some() && c.view().unwrap().decision.is_none() {
            key(c, "Escape");
            continue;
        }
        let t = c.together.as_ref().expect("the program is gone");
        if c.plan_open() || t.waiting.is_some() {
            return c.plan_open();
        }
        c.shown_move = None;
        send(c, Input::Tick);
        std::thread::sleep(Duration::from_micros(200));
    }
    panic!("nothing comes: {}", c.status);
}

fn rome_with_plans(scratch: &Path, seed: u64) -> Option<Client> {
    let mut c = rome(scratch, seed, true)?;
    c.stops.list_first = true;
    Some(c)
}

/// With everything ticked, and a yes to whatever comes besides, it is the program's own game, order for order.
#[test]
fn a_plan_that_is_all_ticked_is_the_programs_own_day() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26201) else {
        return;
    };
    let first = turn(&c);
    let last = first + 3;
    // The turns whose lists were opened. A turn that begins without a question has its list at once, the last one's too.
    let (mut lists, mut asked) = (Vec::new(), 0);
    while turn(&c) < last {
        if until_the_plan(&mut c) {
            let plan = c.plan().unwrap();
            assert_eq!(plan.turn, turn(&c));
            if plan.turn == last {
                break;
            }
            lists.push(plan.turn);
            assert_eq!(plan.ticked(), plan.rows.len());
            // Every unit of the person's stands in it once.
            let units = |r: &&plan::Row| matches!(r.whom, plan::Whom::Unit(_));
            let all = c.view().unwrap().units.len();
            assert_eq!(plan.rows.iter().filter(units).count(), all);
            key(&mut c, "Enter");
            if lists.len() == 2 {
                // One turn without the slides.
                key(&mut c, "Enter");
                assert!(c.plan().unwrap().quick);
            }
            assert!(!c.plan_open());
        } else if turn(&c) < last {
            asked += usize::from(!c.proposes_the_end());
            yes(&mut c);
        }
    }
    // What is asked as a turn begins comes before its list.
    while !until_the_plan(&mut c) {
        yes(&mut c);
    }
    lists.push(c.plan().unwrap().turn);
    let each: Vec<i16> = (first..=last).collect();
    assert_eq!(lists, each, "one each turn");
    let mine = plain(&record(&c));
    let (orders, board, _) = own_game(26201, last);
    let same = mine.iter().zip(&orders).take_while(|(a, b)| a == b).count();
    assert_eq!((same, mine.len()), (orders.len(), orders.len()));
    assert_eq!(session(&c).board(), board);
    // Far less is asked than ordered.
    eprintln!("{asked} asked of {}", orders.len());
    assert!(asked * 8 < orders.len(), "{asked} of {}", orders.len());
}

/// What is not ticked is not done, and what the person does while the list stands open stays theirs.
#[test]
fn the_plan_is_the_persons_to_change() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26213) else {
        return;
    };
    assert!(until_the_plan(&mut c));
    let day = turn(&c);
    let slot = |r: &plan::Row| match r.whom {
        plan::Whom::Unit(e) => Some(e.slot),
        _ => None,
    };
    let plan = c.plan().unwrap();
    let moves: Vec<usize> = plan.of(plan::Group::Moves).map(|r| r.0).collect();
    let (no, mine) = (moves[0], moves[1]);
    let (refused, own) = (
        slot(&plan.rows[no]).unwrap(),
        slot(&plan.rows[mine]).unwrap(),
    );
    let town = plan.of(plan::Group::Cities).next().unwrap().0;
    let plan::Whom::City(city) = plan.rows[town].whom else {
        panic!("a city's row");
    };

    // By clicks: the wheel brings the row into sight, the box is at its left.
    let find = |c: &mut Client, n: usize| {
        for _ in 0..200 {
            if let Some((x, y)) = c.plan_place(n) {
                return (x, y);
            }
            let (x, y) = c.plan_middle();
            send(c, Input::Wheel { x, y, delta: 1 });
        }
        panic!("the row never comes");
    };
    let at = find(&mut c, town);
    send(
        &mut c,
        Input::Click {
            x: at.0 + 6.,
            y: at.1 + 6.,
        },
    );
    assert_eq!(c.plan().unwrap().rows[town].mark, plan::Mark::No);
    let (x, y) = c.plan_middle();
    for _ in 0..200 {
        send(&mut c, Input::Wheel { x, y, delta: -1 });
    }
    let at = find(&mut c, no);
    send(
        &mut c,
        Input::Click {
            x: at.0 + 6.,
            y: at.1 + 6.,
        },
    );
    assert_eq!(c.plan().unwrap().rows[no].mark, plan::Mark::No);
    let at = find(&mut c, mine);
    for _ in 0..2 {
        send(
            &mut c,
            Input::Click {
                x: at.0 + 90.,
                y: at.1 + 6.,
            },
        );
    }
    assert_eq!(c.active.map(|u| u.slot), Some(own));
    assert!(c.plan_open() && c.moving, "{}", c.status);
    key(&mut c, " ");
    assert!(c.plan_open(), "{}", c.status);
    assert_eq!(c.plan().unwrap().rows[mine].mark, plan::Mark::You);
    // A city where the person has ordered something is theirs too, whatever the program had in mind for it.
    let (row, made) = {
        let plan = c.plan().unwrap();
        let mut rows = plan.of(plan::Group::Cities);
        let row = rows
            .find(|(n, r)| *n != town && r.orders.len() > 1)
            .unwrap();
        let plan::Whom::City(e) = row.1.whom else {
            panic!("a city's row");
        };
        (row.0, e)
    };
    let v = c.view().unwrap();
    let (_, items) = (v.production_choices.iter()).find(|p| p.0 == made).unwrap();
    let now = v.observation.cities.iter().find(|c| c.index == made.slot);
    let now = now.unwrap().building;
    let item = *items.iter().find(|i| Some(**i) != now).unwrap();
    c.order(Command::Production { city: made, item }).unwrap();
    c.heed_the_person();
    assert!(c.plan_open());
    assert_eq!(c.plan().unwrap().rows[row].mark, plan::Mark::You);

    key(&mut c, "Enter");
    while turn(&c) == day {
        if !until_the_plan(&mut c) {
            yes(&mut c);
        }
    }
    let record = record(&c);
    let today = record["orders"].as_array().unwrap().iter();
    let today: Vec<&Value> = today.take_while(|o| o["action"] != "end_turn").collect();
    let of = |key: &str, n: usize| today.iter().filter(|o| o[key] == n).count();
    assert_eq!(of("unit", refused), 0);
    assert_eq!(of("city", city.slot), 0);
    let there = |o: &&&Value| o["city"] == made.slot;
    assert!(today.iter().filter(there).all(|o| o["by"] == "person"));
    let by_me: Vec<_> = today.iter().filter(|o| o["unit"] == own).collect();
    assert!(!by_me.is_empty() && by_me.iter().all(|o| o["by"] == "person"));
    let refusals = record["together"]["refused"].as_array().unwrap();
    assert!(refusals
        .iter()
        .any(|r| r["answer"] == "not ticked" && r["order"]["unit"] == refused));
}

/// The person ends the turn while the list stands open: nothing of it is done, and the next turn has its own.
#[test]
fn a_plan_is_for_its_turn_only() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26214) else {
        return;
    };
    assert!(until_the_plan(&mut c));
    let day = turn(&c);
    key(&mut c, "Ctrl+n");
    while turn(&c) == day {
        if c.modal.is_some() {
            key(&mut c, "Enter");
        }
        c.shown_move = None;
        send(&mut c, Input::Tick);
    }
    while !until_the_plan(&mut c) {
        assert!(waiting(&c).asked.is_some(), "only what the game asks");
        yes(&mut c);
    }
    assert_eq!(c.plan().unwrap().turn, turn(&c));
    let record = record(&c);
    let orders = record["orders"].as_array().unwrap().iter();
    let orders: Vec<_> = orders.filter(|o| o["action"].is_string()).collect();
    assert_eq!(orders.len(), 1, "only the person's end of the turn");
    // One by one instead, and by hand.
    c.together_does(Do::OneByOne).unwrap();
    assert!(!until_the_plan(&mut c), "no second list by itself");
    key(&mut c, "Shift+l");
    assert!(until_the_plan(&mut c), "but when it is asked for");
    key(&mut c, "j");
    assert!(!c.plan_open() && !c.program_leads());
}

/// Whoever could move stands first and by himself; those at their posts are gathered by their squares. Nothing is cut off, and
/// the bar and the keys go from one end to the other.
#[test]
fn the_plan_can_be_read_to_its_end() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26215) else {
        return;
    };
    assert!(until_the_plan(&mut c));
    let v = c.view().unwrap();
    let ready = c.ready_units(&v);
    let plan = c.plan().unwrap();
    for (_, row) in plan.of(plan::Group::Stays) {
        let plan::Whom::Unit(unit) = row.whom else {
            panic!("a unit's row");
        };
        assert!(!ready.contains(&unit), "{}", row.title);
        assert!(!row.detail.is_empty(), "{}", row.title);
    }
    assert!(plan.of(plan::Group::Idle).count() > 0);
    let folded = plan.lines().len();
    let all = plan.of(plan::Group::Stays).count();
    c.together
        .as_mut()
        .unwrap()
        .plan
        .as_mut()
        .unwrap()
        .folded
        .clear();
    let plan = c.plan().unwrap();
    let gathered = plan.lines().len() - folded;
    assert!(gathered * 3 < all * 2, "{gathered} lines for {all}");
    let place = plan.lines().into_iter().find_map(|l| match l {
        plan::Line::Place(n) => plan.rows[n].from,
        _ => None,
    });
    let place = place.unwrap();
    let (many, lines) = (plan.at(place).count(), plan.lines().len());
    c.together
        .as_mut()
        .unwrap()
        .plan
        .as_mut()
        .unwrap()
        .opened
        .insert(place);
    assert_eq!(c.plan().unwrap().lines().len(), lines + many);

    // Each line comes into sight on the way down.
    let lines = c.plan().unwrap().lines();
    let mut seen = BTreeSet::new();
    let first = |c: &Client| c.plan().unwrap().first;
    loop {
        let shown = c.plan_in_sight();
        seen.extend(first(&c)..first(&c) + shown.len());
        let before = first(&c);
        key(&mut c, "PageDown");
        if first(&c) == before {
            assert_eq!(shown.last(), lines.last());
            break;
        }
    }
    assert_eq!(seen.len(), lines.len());
    let end = first(&c);
    key(&mut c, "Home");
    assert_eq!(first(&c), 0);
    key(&mut c, "End");
    assert_eq!(first(&c), end);

    // A reason that several have stands once, above them; its tick is for them all.
    let plan = c.plan().unwrap();
    let lines = plan.lines();
    let why = lines.iter().position(|l| matches!(l, plan::Line::Why(_)));
    let why = why.expect("a common reason");
    let plan::Line::Why(head) = lines[why] else {
        unreachable!()
    };
    let those = plan.with_the_reason(head);
    assert!(those.len() > 1);
    for (k, n) in those.clone().enumerate() {
        assert_eq!(lines[why + 1 + k], plan::Line::Row(n));
        assert_eq!(plan.rows[n].why, plan.rows[head].why);
    }
    let reasons: Vec<&String> = plan.of(plan::Group::Moves).map(|(_, r)| &r.why).collect();
    let mut runs = reasons.clone();
    runs.dedup();
    let kinds: BTreeSet<_> = reasons.iter().collect();
    assert_eq!(runs.len(), kinds.len(), "each reason once");
    for mark in [plan::Mark::No, plan::Mark::Yes] {
        let plan = c.together.as_mut().unwrap().plan.as_mut().unwrap();
        let others = plan.ticked();
        plan.tick_those(head);
        assert!(plan.rows[those.clone()].iter().all(|r| r.mark == mark));
        assert_eq!(plan.ticked().abs_diff(others), those.len());
    }

    // A search: letters are letters then, whatever they mean otherwise.
    let all = c.plan().unwrap().lines().len();
    key(&mut c, "Shift+f");
    for letter in ["Shift+r", "o", "m", "j"] {
        key(&mut c, letter);
    }
    key(&mut c, "Backspace");
    let plan = c.plan().unwrap();
    assert_eq!((plan.search.as_str(), plan.typing), ("rom", true));
    let found = plan.lines();
    assert!(found.len() > 2 && found.len() < all);
    for line in &found {
        if let plan::Line::Row(n) = line {
            let row = &plan.rows[*n];
            let words = format!("{} {} {}", row.title, row.detail, row.why);
            assert!(words.to_lowercase().contains("rom"), "{words}");
        }
    }
    key(&mut c, "Enter");
    assert!(c.plan_open() && !c.plan().unwrap().typing);
    key(&mut c, "Escape");
    assert!(c.plan_open(), "the first Esc only ends the search");
    assert_eq!(c.plan().unwrap().lines().len(), all);

    // The bar above the map tells of the row that is looked at: of the city, or of this very unit.
    let v = c.view().unwrap();
    for group in [plan::Group::Cities, plan::Group::Moves] {
        for (n, _) in c
            .plan()
            .unwrap()
            .of(group)
            .map(|r| (r.0, ()))
            .take(9)
            .collect::<Vec<_>>()
        {
            c.choose_row(n);
            let row = &c.plan().unwrap().rows[n];
            assert_eq!(c.told_square(&v), row.from);
            if let plan::Whom::Unit(unit) = row.whom {
                assert_eq!(c.crowd(&v, row.from.unwrap())[0].index, unit.slot);
            }
        }
    }

    // A remark goes with the row that is looked at.
    let n = c.plan().unwrap().of(plan::Group::Moves).next().unwrap().0;
    c.choose_row(n);
    let from = c.plan().unwrap().rows[n].from;
    assert_eq!(c.remark_goes_to().1, from);
}

/// A city that is left to the person has no order of the program's, in no draft and on no turn, until it is given back; and
/// nothing is sold where the person will not have it. The record says what was in the plan.
#[test]
fn what_is_said_once_holds_on_all_turns() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26216) else {
        return;
    };
    c.stops.never_sell = true;
    let begun = turn(&c);
    let mut city = None;
    while turn(&c) < begun + 2 {
        if !until_the_plan(&mut c) {
            yes(&mut c);
            continue;
        }
        let plan = c.plan().unwrap();
        for row in &plan.rows {
            assert!(row.orders.iter().all(|o| o["action"] != "sell"));
        }
        if plan.turn == begun + 2 {
            // It is looked at no more: only two turns are played.
            break;
        }
        let rows: Vec<usize> = plan.of(plan::Group::Cities).map(|r| r.0).collect();
        let slot = |c: &Client, n: usize| match c.plan().unwrap().rows[n].whom {
            plan::Whom::City(e) => e.slot,
            _ => panic!("a city's row"),
        };
        match city {
            None => {
                let first = rows[0];
                assert!(c.city_looked_at().is_none());
                c.choose_row(first);
                assert_eq!(c.city_looked_at(), Some((slot(&c, first), false)));
                c.together_does(Do::LeaveCity).unwrap();
                city = Some(slot(&c, first));
            }
            Some(city) => {
                let row = rows.iter().find(|&&n| slot(&c, n) == city).copied();
                let n = row.expect("it can be given back");
                let row = &c.plan().unwrap().rows[n];
                assert_eq!((row.mark, row.orders.len()), (plan::Mark::You, 0));
            }
        }
        key(&mut c, "Enter");
    }
    let city = city.unwrap();
    let record = record(&c);
    let orders = record["orders"].as_array().unwrap();
    assert!(orders.iter().any(|o| o["action"] == "build"));
    assert!(!orders
        .iter()
        .any(|o| o["action"] == "sell" || o["city"] == city));
    let plans = record["together"]["plans"].as_array().unwrap();
    let turns: Vec<_> = plans.iter().map(|p| p["turn"].clone()).collect();
    assert_eq!(turns, [json!(begun), json!(begun + 1)], "one each turn");
    assert_eq!(plans[0]["taken_over"][0]["city"], city);
    assert!(plans[0]["rows"].as_u64().unwrap() > 20);
    assert!(plans[0]["stay"].as_u64().unwrap() > 50);
}

/// The same with the list of each day, everything ticked, to the scenario's end or over TOTENGINE_TURNS turns; with
/// TOTENGINE_LISTS_FROM the turns before that one are played one proposal at a time. It says how long the lists are and take:
/// TOTENGINE_OWN_GAME=falklands-10101.orders cargo test --release -p totui --lib -- --ignored whole_plans
#[test]
#[ignore = "minutes, and needs a record of the program's own game"]
fn whole_plans_are_the_programs_own_game() {
    let own = std::env::var("TOTENGINE_OWN_GAME").expect("TOTENGINE_OWN_GAME");
    let own: Value = serde_json::from_str(&std::fs::read_to_string(own).unwrap()).unwrap();
    let turns: i16 = std::env::var("TOTENGINE_TURNS").map_or(i16::MAX, |n| n.parse().unwrap());
    let scratch = tempfile::tempdir().unwrap();
    let seat = (
        own["scenario"].as_str().unwrap(),
        own["civ"].as_u64().unwrap() as u8,
    );
    let seed = own["seed"].as_u64().unwrap();
    let mut c = game_of(scratch.path(), seat, seed, true, None).unwrap();
    let from: i16 = std::env::var("TOTENGINE_LISTS_FROM").map_or(0, |n| n.parse().unwrap());
    c.stops.list_first = turn(&c) >= from;
    let last = turn(&c).saturating_add(turns);
    let (mut drafts, mut drafted): (Option<Instant>, Vec<(i16, usize, f64)>) = (None, Vec::new());
    let (mut lists, mut asked) = (0, 0);
    let over =
        |c: &Client| session(c).deadline().is_some() || session(c).phase() == Phase::GameOver;
    while !over(&c) && turn(&c) < last {
        c.shown_move = None;
        if c.modal.is_some() {
            key(&mut c, "Escape");
        } else if c.plan_open() {
            lists += 1;
            let took = drafts.take().map_or(0., |d| d.elapsed().as_secs_f64());
            drafted.push((turn(&c), c.plan().unwrap().rows.len(), took));
            key(&mut c, "Enter");
            key(&mut c, "Enter");
        } else if c.together.as_ref().is_some_and(|t| t.waiting.is_some()) {
            asked += usize::from(!c.proposes_the_end());
            yes(&mut c);
        } else {
            c.stops.list_first = turn(&c) >= from;
            let drafting = c.together.as_ref().is_some_and(|t| t.drafting.is_some());
            drafts = drafts.filter(|_| drafting);
            if drafting {
                drafts.get_or_insert_with(Instant::now);
            }
            send(&mut c, Input::Tick);
        }
    }
    for (turn, rows, took) in &drafted {
        eprintln!("turn {turn}: {rows} rows in {took:.1} s");
    }
    let is_order = |o: &Value| o["action"].is_string();
    let mine: Vec<Value> = plain(&record(&c)).into_iter().filter(is_order).collect();
    let theirs = own["orders"].as_array().unwrap().iter().cloned();
    let theirs: Vec<Value> = theirs.filter(is_order).collect();
    let same = mine.iter().zip(&theirs).take_while(|(a, b)| a == b).count();
    eprintln!(
        "{same} of {} orders the same, {lists} lists, {asked} asked besides, turn {}",
        mine.len(),
        turn(&c)
    );
    assert_eq!(same, mine.len(), "{:?}", mine.get(same));
    if over(&c) {
        assert_eq!(mine.len(), theirs.len());
        assert_eq!(record(&c)["board"], own["board"]);
    }
}

/// A side that a program knows has a button more; Enter begins the game all the same.
#[test]
fn enter_begins_whatever_side_is_chosen() {
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = Client::with_fallback(home, scratch.path().join("saves"), None);
    c.pick_scenario(ROME).unwrap();
    c.focus_the_answer();
    for side in [3, 0, 5, 0] {
        c.action(Action::ScenarioCiv(side)).unwrap();
        assert!(c.holds_the_answer(), "side {side}");
    }
}

/// The page of those who know the scenario: each with its record and plan, and from it one plays with it or looks on.
#[test]
fn who_knows_the_scenario_can_be_read_asked_and_watched() {
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = Client::with_fallback(home, scratch.path().join("saves"), None);
    c.pick_scenario(ROME).unwrap();
    // Another side first: the page chooses the program's own.
    c.action(Action::ScenarioCiv(3)).unwrap();
    let press = |c: &mut Client, label: &str| {
        let button = c.buttons().into_iter().find(|b| b.label.contains(label));
        let button = button.unwrap_or_else(|| panic!("no {label}"));
        let (x, y) = (button.x + 5., button.y + 5.);
        send(c, Input::Click { x, y });
    };
    press(&mut c, "Who knows");
    press(&mut c, "Read its plan");
    let mut pages = 0;
    while c.buttons().iter().any(|b| b.label.starts_with("Next")) {
        press(&mut c, "Next");
        pages += 1;
        assert!(pages < 30);
    }
    assert!(pages > 0, "a plan of several screens");
    key(&mut c, "Enter");
    press(&mut c, "Watch it play");
    let begun = turn(&c);
    assert_eq!(c.view().unwrap().observation.civ, 1);
    let since = Instant::now();
    while turn(&c) < begun + 2 {
        assert!(since.elapsed() < Duration::from_secs(240), "{}", c.status);
        let t = c.together.as_ref().expect("the program");
        assert!(t.waiting.is_none(), "nothing is asked");
        c.shown_move = None;
        if let Some(t) = &mut c.together {
            // Nobody reads here.
            t.boxed = t.boxed.map(|b| b - Duration::from_secs(9));
        }
        assert!(c.program_ticks() || c.advancing || c.modal.is_none());
        send(&mut c, Input::Tick);
    }
    // A key stops it, and from then on it asks.
    while c.modal.is_some() || c.view().unwrap().phase != Phase::Human {
        if let Some(t) = &mut c.together {
            t.boxed = t.boxed.map(|b| b - Duration::from_secs(9));
        }
        c.shown_move = None;
        send(&mut c, Input::Tick);
    }
    key(&mut c, " ");
    assert!(!c.program_plays_on() && c.program_leads());
    until_the_plan(&mut c);
    let orders = record(&c);
    let orders = orders["orders"].as_array().unwrap();
    assert!(orders.iter().all(|o| o["by"] == "program"));
}

/// Our troops near a city of theirs: a no is a war, so a program that has no opinion says yes, and the person reads what a no means.
#[test]
fn a_program_without_an_opinion_withdraws_the_troops() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(c) = rome(scratch.path(), 7, false) else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let (resources, files, _) = files();
    let voice = Voice::new(&resources, ROME, &files.bytes, 1).unwrap();
    let ask = |key| Decision::Emissary {
        id: 1,
        civ: 2,
        key,
        gold: 0,
        about: engine::human::About {
            city: Some(0),
            ..Default::default()
        },
    };
    let city = session(&c).city_named(0).unwrap();
    for (key, default) in [("VIOLATOR", 1), ("VIOLATORS", 1), ("TRIBUTE0", 0)] {
        let q = voice.question(session(&c), &ask(key));
        assert_eq!(q["default"], default, "{key}: {q}");
        assert_eq!(q["city"] == json!(city), default == 1, "{q}");
        let asked = Asked::Decision(ask(key));
        let said = c
            .answer_words(&asked, &json!({"answer": 0}))
            .lines
            .join("|");
        assert_eq!(said.contains("it is war"), default == 1, "{said}");
        assert_eq!(said.contains(&city), default == 1, "{said}");
    }
}

/// Whatever stands on the card of an attack, it says whom it is against, and nothing lies under the keys.
#[test]
fn an_attack_says_against_whom() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26217, true) else {
        return;
    };
    let mut attacks = 0;
    while !c.proposes_the_end() {
        until_it_asks(&mut c);
        if waiting(&c).words.matters.contains(&Matter::Attack) {
            attacks += 1;
            // The longest card: why it asks, and a unit whose words go on in a second line.
            let t = c.together.as_mut().unwrap();
            t.stopped = Some("This is not in the plan.".into());
            let p = t.waiting.as_mut().unwrap();
            p.words.lines[0] = "Horse Archer (veteran), Grassland, shield beside Sirmium".into();
            let whom = p.words.lines[1].clone();
            assert!(whom.starts_with("attacks "), "{whom}");
            assert!(card(&c).contains(&whom), "{:?}", card(&c));
            let mut draws = Vec::new();
            c.program_draw(&mut draws);
            let lowest = draws.iter().filter_map(|d| match d {
                Draw::Words { y, size, .. } => Some(y + f64::from(*size)),
                _ => None,
            });
            let keys = c.card_buttons().into_iter().map(|b| b.y);
            let (lowest, keys) = (lowest.fold(0., f64::max), keys.fold(f64::MAX, f64::min));
            assert!(lowest <= keys, "{lowest} under {keys}");
        }
        if !c.proposes_the_end() {
            yes(&mut c);
        }
    }
    assert!(attacks > 0);
}

/// Lets time pass while the program plays, until it waits for the person, a list stands there, or `enough`.
fn plays_until(c: &mut Client, enough: impl Fn(&Client) -> bool) {
    for _ in 0..400_000 {
        if enough(c) {
            return;
        }
        if let Some(t) = &mut c.together {
            // Nobody reads here.
            t.boxed = t.boxed.map(|b| b - Duration::from_secs(9));
        }
        c.shown_move = None;
        send(c, Input::Tick);
    }
    panic!("it never ends: {}", c.status);
}

fn press(c: &mut Client, label: &str) {
    let button = c.buttons().into_iter().find(|b| b.label.starts_with(label));
    let button = button.unwrap_or_else(|| panic!("no {label}"));
    let (x, y) = (button.x + 5., button.y + 5.);
    if let Some(p) = c.together.as_mut().and_then(|t| t.waiting.as_mut()) {
        p.since -= Duration::from_secs(1);
    }
    send(c, Input::Click { x, y });
}

#[derive(Debug, Clone, Copy)]
enum From {
    List,
    Closed,
    Drafting,
    Proposal,
    ByHand,
}

fn into_state(c: &mut Client, from: From) {
    // What the game asks as a turn begins comes first.
    until_it_asks(c);
    while waiting(c).asked.is_some() {
        yes(c);
        until_it_asks(c);
    }
    if let From::List | From::Closed = from {
        if !c.plan_open() {
            until_it_asks(c);
            key(c, "Shift+l");
        }
        assert!(until_the_plan(c));
        if let From::Closed = from {
            press(c, "×");
            assert!(c.plan_waits() && !c.plan_open());
        }
        return;
    }
    until_it_asks(c);
    match from {
        From::Drafting => {
            key(c, "Shift+l");
            assert!(c.program_drafts());
        }
        From::ByHand => {
            press(c, "I play");
            assert!(!c.program_leads());
        }
        _ => {}
    }
}

/// Each of the three choices begins with a click on a key that is always there, and goes as far as it says.
fn each_choice(seed: u64, from: From) {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), seed, true) else {
        return;
    };
    c.stops.speed = watch::Speed::Fastest;
    into_state(&mut c, from);
    let day = turn(&c);
    press(&mut c, "Let the AI play");
    press(&mut c, "This turn");
    assert!(c.program_plays_on(), "{from:?}: {}", c.status);
    let begun = session(&c).inputs();
    plays_until(&mut c, |c| !c.program_plays_on());
    assert!(c.proposes_the_end(), "{from:?}: {}", c.status);
    assert_eq!(turn(&c), day);
    assert!(session(&c).inputs() > begun + 20, "{from:?}");
    assert!(card(&c).iter().any(|w| w.contains("All of this turn")));
    // Once more there is nothing left, and the turn does not end by it.
    press(&mut c, "Let the AI play");
    press(&mut c, "This turn");
    assert!(!c.program_plays_on() && c.proposes_the_end());
    yes(&mut c);

    into_state(&mut c, from);
    let day = turn(&c);
    for m in Matter::ALL {
        if c.stops.stops(m) != (m == Matter::EndOfTurn) {
            c.stops.flip(m);
        }
    }
    press(&mut c, "Let the AI play");
    press(&mut c, "Until something important");
    plays_until(&mut c, |c| !c.program_plays_on());
    assert!(c.proposes_the_end() && turn(&c) == day, "{from:?}");
    yes(&mut c);

    into_state(&mut c, from);
    let day = turn(&c);
    // All of it is ticked, and nothing stops it all the same.
    press(&mut c, "Let the AI play");
    press(&mut c, "Until I stop it");
    plays_until(&mut c, |c| {
        let human = c.view().unwrap().phase == Phase::Human;
        turn(c) == day + 1 && c.modal.is_none() && human && seat::asked(session(c)).is_none()
    });
    assert!(c.program_plays_on(), "{from:?}: {}", c.status);
    press(&mut c, "Stop, I play");
    assert!(!c.program_leads() && !c.program_plays_on());
    // What was chosen last is the first thing to choose, also in the next game.
    assert_eq!(Stops::load(&c.saves).span, Span::Always);
    press(&mut c, "Let the AI play");
    key(&mut c, "Enter");
    assert!(c.program_plays_on() && c.together.as_ref().unwrap().span == Span::Always);
    // The record says from where to where nobody was asked, and plays to the same board.
    key(&mut c, " ");
    let r = record(&c);
    let alone = r["together"]["plays_on"].as_array().unwrap();
    let hows: Vec<&str> = alone.iter().map(|p| p["how"].as_str().unwrap()).collect();
    let always = "until stopped";
    let all = ["this turn", "until something important", always, always];
    assert_eq!(hows, all);
    for p in alone {
        assert!(p["to_order"].as_u64() >= p["from_order"].as_u64(), "{p}");
    }
    while session(&c).phase() != Phase::Human {
        send(&mut c, Input::Tick);
    }
    let r = record(&c).to_string();
    assert_eq!(replayed(&r), session(&c).board());
}

#[test]
fn it_is_let_play_from_the_list() {
    each_choice(26220, From::List);
}

#[test]
fn it_is_let_play_from_a_list_that_is_closed() {
    each_choice(26221, From::Closed);
}

#[test]
fn it_is_let_play_while_it_makes_its_plan() {
    each_choice(26222, From::Drafting);
}

#[test]
fn it_is_let_play_from_a_proposal() {
    each_choice(26223, From::Proposal);
}

#[test]
fn it_is_let_play_as_the_person_plays() {
    each_choice(26224, From::ByHand);
}

/// Nobody sits beside the person yet: the key is there, and brings the program.
#[test]
fn it_is_let_play_where_nobody_sits_yet() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26225, false) else {
        return;
    };
    while c.modal.is_some() {
        key(&mut c, "Escape");
    }
    press(&mut c, "Let the AI play");
    press(&mut c, "Back");
    assert!(c.together.is_none(), "only the box was opened");
    press(&mut c, "Let the AI play");
    press(&mut c, "This turn");
    assert!(c.program_plays_on());
}

/// Nothing is asked and nothing is stopped: it is the program's own game, order for order, and the record plays it again.
#[test]
fn until_it_is_stopped_it_plays_its_own_game() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26226) else {
        return;
    };
    // From the list, as the person begins it.
    assert!(until_the_plan(&mut c));
    let last = turn(&c) + 4;
    c.stops.speed = watch::Speed::Fastest;
    let_play(&mut c, Span::Always);
    // To the first order of that turn, which is not given any more.
    plays_until(&mut c, |c| turn(c) == last);
    key(&mut c, " ");
    while !until_the_plan(&mut c) {
        yes(&mut c);
    }
    let r = record(&c);
    let (orders, board, _) = own_game(26226, last);
    let mine = plain(&r);
    let same = mine.iter().zip(&orders).take_while(|(a, b)| a == b).count();
    assert_eq!((same, mine.len()), (orders.len(), orders.len()));
    assert_eq!(session(&c).board(), board);
    assert_eq!(replayed(&r.to_string()), board);
}

/// What has no tick is not done by a program that is let play from the list either.
#[test]
fn what_is_not_ticked_is_left_alone_as_it_plays() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26227) else {
        return;
    };
    assert!(until_the_plan(&mut c));
    let plan = c.together.as_mut().unwrap().plan.as_mut().unwrap();
    let (n, row) = plan.of(plan::Group::Moves).next().unwrap();
    let plan::Whom::Unit(unit) = row.whom else {
        panic!("a unit's row");
    };
    plan.tick(n);
    c.stops.speed = watch::Speed::Fastest;
    let_play(&mut c, Span::Turn);
    plays_until(&mut c, |c| !c.program_plays_on());
    let r = record(&c);
    let orders = r["orders"].as_array().unwrap();
    assert!(orders.iter().all(|o| o["unit"] != unit.slot));
    let refused = r["together"]["refused"].as_array().unwrap();
    assert!(refused.iter().any(|r| r["answer"] == "not ticked"));
}

/// A key or a click on the map stops it. What only moves the map, the speeds and the remark do not.
#[test]
fn moving_the_map_does_not_stop_it() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26228) else {
        return;
    };
    c.stage_w = 1366.;
    assert!(until_the_plan(&mut c));
    let_play(&mut c, Span::Always);
    for _ in 0..5 {
        send(&mut c, Input::Tick);
    }
    assert!(c.modal.is_none());
    let pan = c.pan;
    let bar = c.hand().unwrap().bars[1].unwrap();
    send(
        &mut c,
        Input::Scroll {
            down: true,
            to: bar.place.1,
        },
    );
    assert!(c.looks_around() && c.pan != pan);
    let (x, y, _) = c.overview_circle();
    send(&mut c, Input::Overview { x: x + 4., y });
    send(&mut c, Input::Click { x, y });
    let pan = c.pan;
    for _ in 0..30 {
        send(&mut c, Input::Tick);
    }
    assert_eq!(c.pan, pan, "the map stays where the person looks");
    assert!(c.program_plays_on(), "{}", c.status);
    press(&mut c, "Slow");
    assert!(c.program_plays_on() && c.pace() == Some(watch::Speed::Slow));
    key(&mut c, "3");
    assert!(c.program_plays_on() && c.slides_fast());
    press(&mut c, "Remark");
    assert!(matches!(c.modal, Some(Modal::Together(Sheet::Remark))));
    let inputs = session(&c).inputs();
    send(&mut c, Input::Tick);
    assert_eq!(session(&c).inputs(), inputs, "it waits for the remark");
    key(&mut c, "Escape");
    assert!(c.program_plays_on());
    // The map.
    let (x, y, w, h) = c.map_rect();
    let input = Input::Click {
        x: x + w / 2.,
        y: y + h / 2.,
    };
    send(&mut c, input);
    assert!(!c.program_plays_on() && c.program_leads());
    assert_eq!(
        session(&c).inputs(),
        inputs,
        "the click has only stopped it"
    );
    // The person goes on in any way.
    until_it_asks(&mut c);
    key(&mut c, "Shift+l");
    assert!(until_the_plan(&mut c));
    let_play(&mut c, Span::Always);
    key(&mut c, "Escape");
    assert!(!c.program_leads());
    // And a box that only tells something leaves the key that stops it.
    let_play(&mut c, Span::Always);
    c.open(Modal::Notice {
        title: "News",
        lines: vec!["Something has happened.".into()],
    });
    press(&mut c, "Stop, I play");
    assert!(c.modal.is_none() && !c.program_leads());
}

/// The list goes out of sight, is a strip, and comes back as it was; nothing is done by that.
#[test]
fn the_list_can_be_put_away_and_sized() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26229) else {
        return;
    };
    c.stage_w = 1366.;
    assert!(until_the_plan(&mut c));
    let inputs = session(&c).inputs();
    // It begins short: who rests is one closed heading each, and everybody is counted.
    let plan = c.plan().unwrap();
    for group in plan::Group::ALL {
        assert_eq!(plan.folded.contains(&group), group.rests(), "{group:?}");
        let units = plan.of(group).filter(|r| r.1.arm.is_some()).count();
        let said: usize = (plan.arms(group).0.split(", "))
            .filter_map(|w| w.split(' ').next()?.parse::<usize>().ok())
            .sum();
        assert_eq!(said, units);
    }
    assert!(plan.stay() > 50);
    let lines = plan.lines();
    let resting = |l: &&plan::Line| matches!(l, plan::Line::Row(n) if plan.rows[*n].group.rests());
    assert_eq!(lines.iter().filter(resting).count(), 0);

    c.plan_scroll(7);
    let as_it_was = |c: &Client| {
        let plan = c.plan().unwrap();
        (plan.first, plan.folded.clone(), plan.ticked())
    };
    let was = as_it_was(&c);
    let wide = c.map_rect().2;
    for (put, back) in [
        ("»", "«"),
        ("×", "Plan of the day"),
        ("", "Plan of the day"),
    ] {
        match put {
            "" => key(&mut c, "Escape"),
            label => press(&mut c, label),
        }
        assert!(c.plan_waits() && !c.plan_open());
        assert!(c.map_rect().2 > wide + 200.);
        for _ in 0..20 {
            send(&mut c, Input::Tick);
        }
        for k in ["Enter", "Escape"] {
            key(&mut c, k);
            assert!(c.plan_waits() && !c.plan_open() && !c.program_plays_on());
        }
        press(&mut c, back);
        assert!(c.plan_open());
        assert_eq!(as_it_was(&c), was);
        assert_eq!(c.map_rect().2, wide);
    }
    assert_eq!(session(&c).inputs(), inputs, "nothing has been done");

    // Its left edge.
    let edge = c.hand().unwrap().list_edge.unwrap();
    let (x, y) = (edge.0 + 3., edge.1 + 90.);
    assert_eq!(c.hand().unwrap().at(x, y), Some(hand::Grip::List));
    let mut drag = hand::Drag::begin(&c.hand().unwrap(), true, x, y).unwrap();
    let input = drag.to(&c.hand().unwrap(), x + 60., y, false).unwrap();
    send(&mut c, input);
    assert_eq!(c.map_rect().2, wide + 60.);
    let kept = storage::load_enhancements(&c.saves).list;
    assert_eq!(f64::from(kept) + 6., c.plan_width());
    for (to, least) in [(5., bars::MAP_LEAST), (1360., bars::MAP_LEAST)] {
        send(
            &mut c,
            Input::ListEdge {
                to: Some(to),
                done: true,
            },
        );
        assert!(c.map_rect().2 >= least && c.plan_width() >= 290.);
    }
    send(
        &mut c,
        Input::ListEdge {
            to: None,
            done: true,
        },
    );
    assert_eq!(c.map_rect().2, wide);
    // With a unit in hand Escape puts that down and leaves the list.
    let unit = c.ready_units(&c.view().unwrap())[0];
    (c.active, c.moving) = (Some(unit), true);
    key(&mut c, "Escape");
    assert!(c.plan_waits() && c.program_leads());
    // The turn can be ended with the list out of sight; the plan is void then.
    if c.plan_open() {
        key(&mut c, "Escape");
    }
    key(&mut c, "Ctrl+n");
    while c.modal.is_some() && c.view().unwrap().phase == Phase::Human {
        key(&mut c, "Enter");
    }
    assert!(!c.plan_waits());
}

/// No key lies on another, in every state and at every size, and map and list stay usable.
#[test]
fn nothing_overlaps_beside_the_list() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome_with_plans(scratch.path(), 26230) else {
        return;
    };
    assert!(until_the_plan(&mut c));
    let sound = |c: &mut Client, what: &str| {
        for stage in [1024., 1228., 1313., 1366., 1792.] {
            for (side, list) in [(0, 0), (900, 290), (180, 900)] {
                c.stage_w = stage;
                (c.enhancements.side, c.enhancements.list) = (side, list);
                let what = format!("{what} {stage} {side} {list}");
                let buttons = c.buttons();
                for (n, a) in buttons.iter().enumerate() {
                    assert!(a.x >= 0. && a.x + a.w <= stage, "{what}: {}", a.label);
                    assert!(a.y + a.h <= 768., "{what}: {}", a.label);
                    for b in &buttons[n + 1..] {
                        let across = a.x < b.x + b.w && b.x < a.x + a.w;
                        let down = a.y < b.y + b.h && b.y < a.y + a.h;
                        assert!(!(across && down), "{what}: {} on {}", a.label, b.label);
                    }
                }
                let (x, _, w, _) = c.map_rect();
                let end = x + w + bars::BAR + c.plan_width();
                let side = c.side().map_or(stage, |s| s.0);
                assert!(end <= side, "{what}: {end} {side}");
                if stage >= 1228. {
                    assert!(w >= bars::MAP_LEAST, "{what}: the map has {w}");
                }
                let (_, top, _, high) = c.card_rect();
                for b in c.card_keys_now() {
                    assert!(b.y >= top + 52. && b.y + b.h <= top + high, "{what}");
                }
            }
        }
        c.stage_w = 1366.;
        (c.enhancements.side, c.enhancements.list) = (0, 0);
    };
    sound(&mut c, "list");
    let town = c.plan().unwrap().of(plan::Group::Cities).next().unwrap().0;
    c.choose_row(town);
    sound(&mut c, "list and city");
    key(&mut c, "Shift+j");
    sound(&mut c, "choice");
    key(&mut c, "Escape");
    press(&mut c, "»");
    sound(&mut c, "strip");
    press(&mut c, "«");
    press(&mut c, "×");
    sound(&mut c, "closed");
    c.together_does(Do::OneByOne).unwrap();
    until_it_asks(&mut c);
    sound(&mut c, "proposal");
    let_play(&mut c, Span::Always);
    sound(&mut c, "playing");
    press(&mut c, "Stop, I play");
    sound(&mut c, "by hand");
}

/// What is near a city of ours is within two steps of it.
#[test]
fn only_what_is_near_a_city_threatens_it() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(c) = rome(scratch.path(), 26231, false) else {
        return;
    };
    let v = c.whole_view().unwrap();
    let o = &v.observation;
    let city = o.cities.iter().find(|c| c.owner == o.civ).unwrap();
    assert!(c.beside_a_city(&v, (city.x, city.y + 4)));
    let far = (0..o.h).flat_map(|y| (0..o.w2).map(move |x| (x, y)));
    let far = far.filter(|at| (at.0 + at.1) % 2 == 0 && !c.beside_a_city(&v, *at));
    for (x, y) in far.take(4000) {
        let near = |c: &&engine::player::CityView| {
            c.owner == o.civ && (c.x.abs_diff(x) + c.y.abs_diff(y)) / 2 <= 2
        };
        assert!(!o.cities.iter().any(|c| near(&c)), "{x} {y}");
    }
}
