use super::show::Beat;
use super::*;

/// A new world from the setup screen, with each bot. Self-skips without CIVTOT_HOME.
#[test]
fn a_new_world_is_watched_from_the_setup_screen() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    for bot in [AiPolicy::BuiltIn1, AiPolicy::OriginalUnits1] {
        let scratch = tempfile::tempdir().unwrap();
        let mut c = Client::with_fallback(home.clone(), scratch.path().join("saves"), None);
        (c.seed, c.size) = ("5".into(), 2);
        c.opponents = bot;
        click(&mut c, "Watch: the computer plays every civ");
        assert!(c.watching() && c.frame().advancing, "{}", c.status);
        assert!(c.status.contains(bot_name(bot)) && c.status.contains("seed 5"));
        key(&mut c, "4");
        for _ in 0..4000 {
            pass(&mut c, 5.);
            if c.view().unwrap().observation.turn >= 5 {
                break;
            }
        }
        let v = c.view().unwrap();
        assert!(v.observation.turn >= 5 && v.decision.is_none(), "{bot:?}");
        assert!(!v.observation.cities.is_empty(), "{bot:?}");
    }
}

fn send(c: &mut Client, input: Input) {
    let id = 1 + c.receipts.keys().max().copied().unwrap_or(0);
    c.input(c.revision, id, input).unwrap();
}

fn key(c: &mut Client, key: &str) {
    send(c, Input::Key { key: key.into() });
}

fn click(c: &mut Client, label: &str) {
    if matches!(&c.modal, Some(Modal::ScenarioStart(choice)) if !choice.seats_open) {
        for page in [brief::Page::Front, brief::Page::Options] {
            if c.buttons().iter().any(|b| b.label.contains(label)) {
                break;
            }
            c.start_box_page(page);
        }
    }
    if c.in_gallery() && label != "Options" {
        click(c, "Options");
    }
    let buttons = c.buttons();
    let b = buttons.iter().find(|b| b.label.contains(label));
    let b = b.unwrap_or_else(|| panic!("no {label}: {}", c.status));
    let (x, y) = (b.x + 3., b.y + 3.);
    send(c, Input::Click { x, y });
}

/// Turns the clock and lets it work.
fn pass(c: &mut Client, seconds: f64) {
    c.watch.as_mut().unwrap().clock += Duration::from_secs_f64(seconds);
    send(c, Input::Tick);
}

fn revision(c: &Client) -> u64 {
    c.view().unwrap().revision
}

fn show(c: &Client) -> &Show {
    &c.watch.as_ref().unwrap().show
}

/// Fall of Rome from the start box, with nobody at any seat; `None` without the installation.
fn rome(scratch: &Path) -> Option<Client> {
    let file = "FallRome/ROMFALL.scn";
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return None;
    };
    if !Path::new(&home).join(file).is_file() {
        eprintln!("skipping: no FallRome scenario");
        return None;
    }
    let mut c = Client::with_fallback(home, scratch.join("saves"), None);
    c.seed = "7".into();
    c.pick_scenario(file).unwrap();
    // The bot and the rules of these expectations, whatever the engine proposes.
    if let Some(Modal::ScenarioStart(choice)) = &mut c.modal {
        choice.picked = true;
        choice.wants = AiPolicy::BuiltIn1;
        choice.settle();
        choice.totpp_rules = false;
    }
    click(&mut c, "Watch ToTEngine's own AI play every side");
    Some(c)
}

/// The picture never leaves the map, wherever the camera is sent.
#[test]
fn the_camera_stops_at_the_end_of_the_map() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    key(&mut c, "h");
    let o = c.view().unwrap().observation;
    for at in [(0, 0), (75, 1), (74, o.h - 1), (o.w2 - 1, o.h - 1)] {
        c.look_at_for_tests(at);
        let (_, my, _, mh) = c.map_rect();
        let (top, bottom) = (c.pan.1, c.pan.1 + f64::from(o.h - 1) * 16. * c.zoom);
        assert!(
            top <= my + 39. && bottom >= my + mh - 1.,
            "{at:?}: {top} {bottom}"
        );
    }
}

/// It begins at home, whoever is followed, and shows nothing beyond the map.
#[test]
fn it_begins_where_the_followed_side_is_at_home() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let (mut places, mut elsewhere) = (std::collections::BTreeSet::new(), 0);
    for civ in 1..8 {
        c.pan = (5000., 5000.);
        c.show_from(Some(Follow::Civ(civ)), None, false);
        let v = c.view().unwrap();
        let at = c
            .loaded
            .as_ref()
            .unwrap()
            .session
            .watched_home(civ)
            .unwrap();
        let there = v.observation.cities.iter().find(|k| (k.x, k.y) == at);
        assert_eq!(there.unwrap().owner, civ);
        assert!(c.spot_for_tests(at).is_some(), "{civ} at {at:?}");
        let (_, my, _, mh) = c.map_rect();
        let bottom = c.pan.1 + f64::from(v.observation.h - 1) * 16. * c.zoom;
        assert!(c.pan.1 <= my + 39. && bottom >= my + mh - 1., "{civ}");
        places.insert(at);
        let first = v.observation.cities.iter().find(|k| k.owner == civ);
        elsewhere += usize::from(first.map(|k| (k.x, k.y)) != Some(at));
    }
    assert_eq!(places.len(), 7);
    assert!(elsewhere > 0, "the capital, not any city");
}

/// At the fastest speed nothing glides, but the city that is told of is in the picture.
#[test]
fn the_fastest_speed_shows_the_city_it_tells_of() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    key(&mut c, "4");
    let mut moved = 0;
    for _ in 0..4000 {
        let (pan, had) = (c.pan, show(&c).caption.clone());
        pass(&mut c, 5.);
        let Some((_, line)) = show(&c).caption.clone().filter(|l| Some(l) != had.as_ref()) else {
            continue;
        };
        let towns = c.view().unwrap().observation.cities;
        let told = towns
            .iter()
            .find(|k| line.contains(&format!("take {} from", k.name)));
        if let Some(k) = told.filter(|_| line.contains("West Romans")) {
            assert!(c.comfortably_in_view((k.x, k.y), true), "{line}");
            moved += usize::from(c.pan != pan);
        }
        if moved > 1 {
            return;
        }
    }
    panic!("{moved} times");
}

/// Ticks until the round has been played and its telling begins.
fn play_round(c: &mut Client) {
    for _ in 0..4000 {
        send(c, Input::Tick);
        if !show(c).idle() {
            return;
        }
    }
    panic!("nothing to tell: {}", c.status);
}

#[test]
fn a_round_is_told_scene_by_scene_and_catches_up_with_the_game() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    // In captions and cards, without the list of events.
    key(&mut c, "m");
    let before = show(&c).pieces.clone();
    let opening = show(&c).head.clone();
    assert!(opening.when.ends_with("Turn 0"), "{}", opening.when);
    assert_eq!(opening.table[0].1, "West Romans");
    assert_eq!((opening.table[0].2, opening.table[0].3), (43, Some(35)));
    play_round(&mut c);
    // The game is a round ahead; the stage and the head line are still where the telling begins.
    assert_eq!(c.view().unwrap().observation.turn, 1);
    assert_eq!(show(&c).pieces, before);
    assert_eq!(show(&c).head.when, opening.when);
    // One date on the screen, the one that is told.
    let stage = std::mem::replace(&mut c.stage_w, 1365.);
    let dates: Vec<_> = (c.frame().draws.into_iter())
        .filter_map(|d| match d {
            Draw::Text { text, .. } if text.contains(" · Turn ") || text.contains(", turn ") => {
                Some(text.replace(" · T", ", t"))
            }
            _ => None,
        })
        .collect();
    assert!(dates.len() >= 2, "{dates:?}");
    let other: Vec<_> = dates.iter().filter(|t| !t.contains(", turn 0")).collect();
    assert!(other.is_empty(), "{other:?}");
    c.stage_w = stage;

    let mut captions = Vec::new();
    let (mut attacks, mut cities, mut cards) = (0, 0, 0);
    for _ in 0..200 {
        let step = revision(&c);
        let shown = show(&c);
        match shown.beat(Duration::ZERO).map(|b| b.0) {
            Some(Beat::Attack(f)) => {
                attacks += 1;
                // Followed: West Rome. Named: both sides, and where.
                assert!(f.attacker.0 == 1 || f.defender.0 == 1);
                let (_, line) = shown.caption.clone().unwrap();
                assert!(line.contains(" attack") && line.contains("Roman"), "{line}");
                let (_, middle) = (f.from, f.at);
                assert!(
                    c.spot_for_tests(middle).is_some(),
                    "out of the picture: {line}"
                );
            }
            Some(Beat::Outcome(f, gone)) => {
                // Who fell is still there while it is decided, and leaves after.
                assert!(!f.won || !gone.is_empty());
            }
            Some(Beat::City(at, owner, _)) => {
                cities += 1;
                let town = shown.town(*at).map(|t| t.owner);
                assert_eq!(town, *owner);
            }
            Some(Beat::Card(title, lines)) => {
                cards += 1;
                assert!(title.is_empty() || title.ends_with("Turn 1"), "{title}");
                assert!(!lines.is_empty());
            }
            _ => {}
        }
        captions.extend(shown.caption.clone().map(|c| c.1));
        if shown.idle() {
            break;
        }
        assert_eq!(revision(&c), step);
        pass(&mut c, 20.);
    }
    assert!(attacks > 0 && cities > 0 && cards == 1, "{captions:#?}");
    assert!(attacks <= 8, "a round is told, not listed: {attacks}");
    let taken = " from the West Romans";
    assert!(captions.iter().any(|l| l.contains(taken)), "{captions:#?}");
    // Then the stage is the game again.
    let o = c.view().unwrap().observation;
    send(&mut c, Input::Tick);
    let owners: Vec<_> = show(&c).towns.iter().map(|t| (t.at, t.owner)).collect();
    let real: Vec<_> = o.cities.iter().map(|k| ((k.x, k.y), k.owner)).collect();
    assert_eq!(owners, real);
    assert!(show(&c).head.when.ends_with("Turn 1"));
}

#[test]
fn a_picture_shows_one_figure_a_tile_and_no_garrison() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    // Zoom and size: the pictures are drawn at whole multiples.
    for height in [768, 1080, 1536] {
        send(&mut c, Input::Pixels { height });
        let pixels = f64::from(height) / 768.;
        let level = c.zoom * pixels;
        assert!(
            (level - level.round()).abs() < 1e-9 && level >= 1.,
            "{level}"
        );
        for pan in [c.pan.0, c.pan.1] {
            let on = pan * pixels;
            assert!((on - on.round()).abs() < 1e-6, "{on}");
        }
    }
    send(&mut c, Input::Pixels { height: 768 });
    let zoom = c.zoom;
    key(&mut c, "+");
    assert_eq!(c.zoom, zoom * 2.);
    key(&mut c, "-");
    assert_eq!(c.zoom, zoom);
    let north = show(&c).towns.iter().find(|t| t.name == "Eburacum");
    let north = north.unwrap().at;
    c.look_at_for_tests(north);
    let v = c.view().unwrap();
    let towns: Vec<_> = show(&c).towns.iter().map(|t| t.at).collect();
    let in_sight = |at: (u16, u16)| c.spot_for_tests(at).is_some();
    let open: std::collections::BTreeSet<_> = (v.observation.units.iter())
        .map(|u| (u.x, u.y))
        .filter(|at| !towns.contains(at) && in_sight(*at))
        .collect();
    let mut draws = Vec::new();
    c.watch_draw(&mut draws, &v);
    let figures = draws
        .iter()
        .filter(|d| matches!(d, Draw::Sprite { sprite, .. } if sprite.starts_with("unit-")));
    // Fewer than tiles: the packed army of barbarians in the north is drawn as one.
    let figures = figures.count();
    assert!(
        figures > 0 && figures < open.len(),
        "{figures} of {}",
        open.len()
    );
    let army =
        (draws.iter()).any(|d| matches!(d, Draw::Text { text, .. } if text.ends_with(" units")));
    assert!(army);
    let table = &show(&c).head.table;
    assert_eq!(
        table.last().map(|r| (r.0, r.1.as_str())),
        Some((0, "Barbarians"))
    );
}

/// The original's AI is proposed for watching and for playing, and another choice holds for both.
#[test]
fn one_choice_of_bot_serves_play_and_watch() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let file = "FallRome/ROMFALL.scn";
    if !Path::new(&home).join(file).is_file() {
        eprintln!("skipping: no FallRome scenario");
        return;
    }
    let scratch = tempfile::tempdir().unwrap();
    let mut c = Client::with_fallback(home, scratch.path().join("saves"), None);
    c.pick_scenario(file).unwrap();
    let both = |c: &Client| {
        let Some(Modal::ScenarioStart(choice)) = &c.modal else {
            panic!("{}", c.status);
        };
        (choice.policy, choice.bot())
    };
    let (own, original) = (AiPolicy::BuiltIn1, AiPolicy::OriginalUnits1);
    assert_eq!(both(&c), (original, original));
    click(&mut c, "Opponents: ");
    assert_eq!(both(&c), (own, own));
    click(&mut c, "Opponents: ");
    assert_eq!(both(&c), (original, original));
    click(&mut c, "Watch the original's AI play every side");
    assert!(
        c.watching() && c.status.contains("the original's AI"),
        "{}",
        c.status
    );
}

/// Fall of Rome from the start box, with nobody at any seat.
#[test]
fn a_scenario_is_watched_paused_stepped_and_seen_from_other_sides() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    assert!(c.watching() && c.modal.is_none(), "{}", c.status);
    let frame = c.frame();
    assert!(frame.watching && frame.advancing && frame.phase == "Opponents");
    assert_ne!(c.seed, "7", "the next game is another one");
    assert!(c.status.contains("seed 7"));
    play_round(&mut c);
    assert!(c.receipts.len() < 3, "ticks leave no receipts");

    // Pause, one step, and on.
    key(&mut c, " ");
    let still = c.frame().draws.len();
    pass(&mut c, 10.);
    assert_eq!(c.frame().draws.len(), still);
    assert!(!c.frame().advancing);
    key(&mut c, "s");
    assert!(show(&c).caption.is_some() || show(&c).card.is_some());
    assert!(!c.frame().advancing);
    click(&mut c, "Play [Space]");
    assert!(c.frame().advancing);

    // Another side's map is smaller than the whole one, which comes last again.
    let units = |c: &Client| c.view().unwrap().observation.units.len();
    let all = units(&c);
    key(&mut c, "v");
    assert!(units(&c) < all, "{}", c.status);
    assert_eq!(show(&c).pieces.len(), units(&c));
    for _ in 0..8 {
        if c.status == "The whole map." {
            break;
        }
        key(&mut c, "v");
    }
    assert_eq!((units(&c), c.view().unwrap().observation.civ), (all, 1));

    // Whom the camera follows: from West Rome to the next civ, at last everybody, nobody.
    let follow = |c: &Client| c.watch.as_ref().unwrap().follow;
    assert_eq!(follow(&c), Follow::Civ(1));
    key(&mut c, "f");
    assert_eq!(
        (follow(&c), c.status.as_str()),
        (Follow::Civ(2), "Following the Anglo-Saxons.")
    );
    for _ in 0..7 {
        key(&mut c, "f");
    }
    assert_eq!(follow(&c), Follow::Here);
    key(&mut c, "f");
    assert_eq!(follow(&c), Follow::Civ(1));

    // Nothing here plays, and nothing is saved.
    let before = c.loaded.as_ref().unwrap().session.checkpoint("");
    assert!(c.order(Command::EndTurn).is_err());
    key(&mut c, "Ctrl+s");
    assert!(c.modal.is_none() && c.status.contains("not saved"));
    assert_eq!(c.loaded.as_ref().unwrap().session.checkpoint(""), before);

    // A box of the game closes by itself; a window of the person's holds the game.
    c.open(Modal::Notice {
        title: "Scenario rules",
        lines: vec!["This scenario ends in five turns.".into()],
    });
    send(&mut c, Input::Tick);
    assert!(c.modal.is_some() && c.frame().advancing);
    // Paused, it stays; the keys work over it.
    key(&mut c, " ");
    pass(&mut c, 10.);
    assert!(c.modal.is_some() && c.status == "Paused.");
    key(&mut c, " ");
    pass(&mut c, 10.);
    assert!(c.modal.is_none());
    key(&mut c, "?");
    assert!(c.modal.is_some() && !c.frame().advancing);
    let held = revision(&c);
    pass(&mut c, 100.);
    assert_eq!(revision(&c), held);
    key(&mut c, "Escape");
    assert!(c.frame().advancing);

    // The strip ends within the narrowest stage.
    c.stage_w = f64::from(WIDTH);
    let buttons = c.watch_buttons();
    assert!(buttons.iter().all(|b| b.x + b.w <= c.stage_w - 20.));
    // Only the map, all over the stage, and back by the same key.
    let labels = |c: &Client| c.buttons().len();
    let (shown, map) = (labels(&c), c.map_rect());
    key(&mut c, "h");
    assert_eq!((labels(&c), c.map_rect()), (0, (0., 0., c.stage_w, 768.)));
    assert!(c.frame().film && c.frame().advancing);
    key(&mut c, "h");
    assert_eq!((labels(&c), c.map_rect()), (shown, map));

    // Fastest: whole rounds, and the log keeps what happened. The browser names the upper row's digits so.
    key(&mut c, "Digit4");
    assert_eq!(c.watch.as_ref().unwrap().speed, Speed::Fastest);
    let turn = |c: &Client| c.view().unwrap().observation.turn;
    let now = turn(&c);
    for _ in 0..4000 {
        pass(&mut c, 5.);
        if turn(&c) > now {
            break;
        }
    }
    assert_eq!(turn(&c), now + 1);
    let log = &c.notice_log;
    assert!(log.iter().any(|(_, l)| l.contains(" take ")), "{log:?}");
}

#[test]
fn a_fights_labels_leave_the_names_of_cities_readable() {
    use super::draw::{clear_of, plate_of};
    let city = plate_of(200., 100., "Mediolanum · 4", 15);
    let below = plate_of(205., 118., "Vandals", 15);
    let taken = [city, below];
    let meets = |y: f64, h: f64| taken.iter().any(|t| y < t.1 + t.3 && t.1 < y + h);
    for up in [true, false] {
        let label = plate_of(210., 104., "West Romans", 17);
        let y = clear_of(&taken, label, up);
        assert!(!meets(y, label.3), "{y}");
        assert_eq!(y < label.1, up);
    }
    // Beside them it stays where it was.
    let far = plate_of(500., 104., "Huns", 17);
    assert_eq!(clear_of(&taken, far, true), far.1);
}

#[test]
fn a_type_that_names_its_civ_says_it_once() {
    use super::show::owned;
    for (civ, unit, wanted) in [
        ("Sea People", "Sea Peoples", "Sea Peoples"),
        ("Hun", "Hun Archer", "Hun Archer"),
        ("West Roman", "Roman Warship", "West Roman Warship"),
        ("West Roman", "WRE Legion", "West Roman WRE Legion"),
        ("Vandal", "Horsemen", "Vandal Horsemen"),
        ("", "Archer", "Archer"),
    ] {
        assert_eq!(owned(civ, unit), wanted);
    }
}

#[test]
fn an_adjective_has_no_article_before_a_unit() {
    use super::show::{owned, without_article};
    for (stored, unit, wanted) in [
        ("The Tribe", "Gallic Warriors", "Tribe Gallic Warriors"),
        ("the Tribe", "Archer", "Tribe Archer"),
        ("Theban", "Archer", "Theban Archer"),
        ("West Roman", "Legion", "West Roman Legion"),
        ("The", "Archer", "The Archer"),
    ] {
        assert_eq!(owned(without_article(stored), unit), wanted);
    }
}

#[test]
fn a_side_named_as_a_state_reads_as_one() {
    use super::show::Side;
    for (name, wanted) in [
        ("West Romans", "the West Romans"),
        ("The Tribe", "the Tribe"),
        ("French", "the French"),
        ("Sung Chinese", "the Sung Chinese"),
        ("United States", "the United States"),
        ("British Empire", "the British Empire"),
        ("Austria", "Austria"),
        ("South Vietnam", "South Vietnam"),
        ("everybody", "everybody"),
    ] {
        assert_eq!(Side::new(name).the(), wanted);
    }
}

/// An author's lines stay as they are where they fit; a longer one runs on in the next, and a cut is seen.
#[test]
fn an_events_long_lines_run_on() {
    use super::show::card_lines;
    let long = "^^ None have seen the bowmaster since he was hired to scout around the old mill\n\
                ^^ and the dark woods.\n^\n^^ Nobody asks.\n";
    assert_eq!(
        card_lines(long),
        [
            "None have seen the bowmaster since he was hired to scout around the old",
            "mill and the dark woods.",
            "Nobody asks."
        ]
    );
    let many: String = (0..12).map(|n| format!("Line {n}.\n")).collect();
    let lines = card_lines(&many);
    assert_eq!((lines.len(), lines[9].as_str()), (10, "Line 9. …"));
}

/// The marks for the layout at a line's start are never drawn: not on the card, in the log, or in the
/// ordinary event box. Self-skips without CIVTOT_HOME.
#[test]
fn an_events_layout_marks_are_not_drawn() {
    let words = "^^ROMANS SITED!\n^\n^A party has landed.\nA battle is expected! 2^3\n";
    let bare = [
        "ROMANS SITED!",
        "A party has landed.",
        "A battle is expected! 2^3",
    ];
    let boxed = event_box_lines(words);
    assert_eq!(boxed, [bare[0], "", bare[1], bare[2]]);

    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    c.watch.as_mut().unwrap().speed = Speed::Normal;
    c.tell_event(words);
    let beats = &show(&c).beats;
    let card = beats.iter().rev().find_map(|b| match b {
        Beat::Card(_, lines) => Some(lines.clone()),
        _ => None,
    });
    assert_eq!(card.unwrap(), bare);
}

/// A small installation in `home`: Test of Time's texts and sheets, and one folder of an older edition's scenarios.
fn with_old_scenario(home: &Path, tot: &Path, folder: &Path) {
    let copy = |from: &Path, to: &Path| {
        std::fs::create_dir_all(to).unwrap();
        for entry in std::fs::read_dir(from).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            let wanted = [".txt", ".scn", ".gif"].iter().any(|e| name.ends_with(e))
                || crate::resources::ART_NAMES
                    .iter()
                    .any(|a| name == format!("{a}.bmp"));
            if wanted && entry.path().is_file() {
                std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
            }
        }
    };
    copy(tot, home);
    copy(&tot.join("Original"), &home.join("Original"));
    copy(folder, &home.join("Old"));
}

/// Scenarios of the older editions, converted: each opens with the line that says so first, starts, is watched for some
/// rounds with each bot, and a saved game goes on as the one that was not saved. Self-skips without both installations.
#[test]
fn old_scenarios_open_play_and_restore() {
    let (Ok(tot), Ok(mge)) = (std::env::var("CIVTOT_HOME"), std::env::var("CIVMGE_HOME")) else {
        eprintln!("skipping: CIVTOT_HOME or CIVMGE_HOME unset");
        return;
    };
    for (folder, file, seats) in [
        ("ALEXANDR", "Alexandr.scn", 7),
        ("CRUSADES", "crusades.scn", 7),
        ("CIVILWAR", "civilwar.SCN", 7),
    ] {
        let scratch = tempfile::tempdir().unwrap();
        let home = scratch.path().join("home");
        let from = Path::new(&mge).join("SCENARIO").join(folder);
        with_old_scenario(&home, Path::new(&tot), &from);
        let path = format!("Old/{file}");
        for bot in [AiPolicy::BuiltIn1, AiPolicy::OriginalUnits1] {
            let saves = scratch.path().join(format!("saves-{bot:?}"));
            let home = home.to_string_lossy().into_owned();
            let mut c = Client::with_fallback(home, saves, None);
            c.pick_scenario(&path).unwrap();
            let Some(Modal::ScenarioStart(choice)) = &mut c.modal else {
                panic!("{path}: {}", c.status);
            };
            assert_eq!(choice.preflight.gaps[0], engine::scenario::CONVERTED);
            assert!(choice.preflight.civs.len() <= seats && !choice.preflight.civs.is_empty());
            if bot == AiPolicy::OriginalUnits1 && !choice.offers_original() {
                eprintln!("{path}: {:?}", choice.preflight.gaps);
            }
            (choice.policy, choice.picked) = (bot, true);
            // A partner is known in a folder of any name; its card watches itself, and a line below watches the AI.
            let (who, watch) = match (choice.partner().is_some(), bot) {
                (true, bot) => {
                    let line = format!("Watch {} play every side", bot_name(bot));
                    (line.clone(), line)
                }
                (false, AiPolicy::BuiltIn1) => {
                    ("ToTEngine's own AI plays every side".into(), "Watch".into())
                }
                (false, _) => (
                    "The standard AI (the original's) plays every side".into(),
                    "Watch".into(),
                ),
            };
            let said = c.frame().draws.into_iter().filter_map(|d| match d {
                Draw::Text { text, .. } => Some(text),
                _ => None,
            });
            let said = said.collect::<Vec<_>>().join(" ");
            assert!(said.contains(&who), "{path}: {said}");
            click(&mut c, &watch);
            assert!(c.watching(), "{path}, {bot:?}: {}", c.status);
            let start = c.view().unwrap().observation.turn;
            key(&mut c, "4");
            for _ in 0..4000 {
                pass(&mut c, 5.);
                if c.view().unwrap().observation.turn >= start + 2 {
                    break;
                }
            }
            let v = c.view().unwrap();
            assert!(
                v.observation.turn >= start + 2,
                "{path}, {bot:?}: {}",
                c.status
            );
        }
        a_saved_game_goes_on(&home, &path);
    }
}

/// A person against the built-in AI: two rounds, then the saved game, which keeps the converted file, is restored from
/// that and the same folder.
fn a_saved_game_goes_on(home: &Path, path: &str) {
    let load = |kept| crate::resources::Resources::load_scenario_inputs(home, path, kept, true);
    let (resources, files) = load(None).unwrap();
    let number = tot_kit::old_save::old_number(&files.bytes);
    assert_eq!((files.bytes[10], number), (0x32, Some(0x27)));
    let identity = resources.scenario_identity();
    let events = |f: &crate::resources::ScenarioFiles| {
        f.events.first.clone().map(engine::events::EventEngine::new)
    };
    let input = engine::human::ScenarioInput {
        path: &files.path,
        snapshot: &files.bytes,
        rules: resources.rules.clone(),
        events: events(&files),
    };
    let civ = tot_kit::parse_sav(&files.bytes).unwrap().player_civ;
    let bot = AiPolicy::BuiltIn1;
    let mut game =
        HumanSession::scenario_initialized_current(input, civ, bot, 7, &identity).unwrap();
    game.ask_corrections().unwrap();
    let start = game.view().observation.turn;
    for _ in 0..2000 {
        let v = game.view();
        if v.observation.turn >= start + 2 {
            break;
        }
        if v.phase == Phase::Opponents {
            game.advance(64);
            continue;
        }
        let command = match &v.decision {
            Some(Decision::Research { id, available, .. }) => Command::Research {
                decision: *id,
                advance: available[0],
            },
            Some(other) => panic!("{path}: {other:?}"),
            None => Command::EndTurn,
        };
        let id = game.next_request_id().unwrap();
        let request = Request {
            civ,
            revision: v.revision,
            id,
            command,
        };
        game.submit(request).unwrap();
    }
    let v = game.view();
    assert!(v.observation.turn >= start + 2, "{path}");
    let text = game.checkpoint(&identity);
    let (resources, files) = load(Some(files.bytes.clone())).unwrap();
    assert_eq!(resources.scenario_identity(), identity);
    let source = Some((&files.bytes[..], events(&files)));
    let restored =
        HumanSession::restore_with(resources.rules.clone(), &identity, &text, source).unwrap();
    assert_eq!(restored.view(), v, "{path}");
    assert_eq!(restored.checkpoint(&identity), text);
}

/// An older scenario with an Events file for each civ: the preflight names the one of the chosen civ, the game has its
/// events, and a saved game finds them again. The files are made up; self-skips without both installations.
#[test]
fn each_civs_own_events_are_taken() {
    let (Ok(tot), Ok(mge)) = (std::env::var("CIVTOT_HOME"), std::env::var("CIVMGE_HOME")) else {
        eprintln!("skipping: CIVTOT_HOME or CIVMGE_HOME unset");
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    let from = Path::new(&mge).join("SCENARIO/ALEXANDR");
    with_old_scenario(&home, Path::new(&tot), &from);
    let events = |turn: u32| {
        format!("@BEGINEVENTS\n@IF\nTURN\nturn={turn}\n@THEN\nTEXT\nHello\nENDTEXT\n@ENDIF\n@ENDEVENTS\n")
    };
    let write = |name: &str, turn| std::fs::write(home.join("Old").join(name), events(turn));
    write("Events-M.txt", 71).unwrap();
    write("events_per.TXT", 72).unwrap();
    let client = || {
        let home = home.to_string_lossy().into_owned();
        Client::with_fallback(home, scratch.path().join("saves"), None)
    };
    let path = "Old/Alexandr.scn";
    let bound = |c: &Client| c.loaded.as_ref().unwrap().identity.clone();
    let start = |name: &str| {
        let mut c = client();
        c.pick_scenario(path).unwrap();
        let Some(Modal::ScenarioStart(choice)) = &mut c.modal else {
            panic!("{}", c.status);
        };
        let civs = &choice.preflight.civs;
        choice.civ = civs.iter().position(|c| c.name.contains(name)).unwrap();
        let shown = choice.events[0][choice.civ].clone();
        assert!(choice.preflight.gaps[1].contains("an Events file for each civilization"));
        let choice = choice.clone();
        c.start_scenario(&choice).unwrap();
        (c, shown)
    };
    for (name, file) in [
        ("Macedonian", "Events-M.txt"),
        ("Persians", "events_per.TXT"),
    ] {
        let (c, shown) = start(name);
        assert_eq!(shown.as_deref(), Some(file));
        let line = format!("\nevents old/{} ", file.to_lowercase());
        assert!(bound(&c).contains(&line), "{}", bound(&c));
        let loaded = c.loaded.as_ref().unwrap();
        let text = loaded.session.checkpoint(&loaded.identity);
        let origin = HumanSession::checkpoint_scenario(&text).unwrap();
        let mut again = client();
        let snapshot = loaded.scenario_snapshot.as_ref().unwrap();
        storage::save_scenario(&again.saves, name, &text, snapshot).unwrap();
        again.restore_scenario(&origin, &text).unwrap();
        assert_eq!(bound(&again), bound(&c));
        assert_eq!(again.view(), c.view());
    }
    // The others have none, and play with what `Events.txt` says.
    assert_eq!(start("Egyptians").1, None);
    // Two files that could be the same civ's, one that could be two civs' (Independent Greeks and Indians), one that is
    // nobody's: then none is taken.
    for name in ["events-mac.txt", "Events-In.txt", "Events-old.txt"] {
        write(name, 73).unwrap();
        let mut c = client();
        c.pick_scenario(path).unwrap();
        let Some(Modal::ScenarioStart(choice)) = &c.modal else {
            panic!("{}", c.status);
        };
        let gaps = choice.preflight.gaps.join("|");
        assert!(choice.events[0].iter().all(Option::is_none), "{name}");
        assert!(!gaps.contains("for each civilization"), "{gaps}");
        std::fs::remove_file(home.join("Old").join(name)).unwrap();
    }
}

/// A scenario in which nobody begins on the first map is watched on all of them, by itself. Self-skips without Midgard.
#[test]
fn where_the_first_map_is_empty_all_are_watched() {
    let Ok(tot) = std::env::var("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let home = scratch.path().join("home");
    with_old_scenario(&home, Path::new(&tot), &Path::new(&tot).join("Midgard"));
    let path = home.join("Old/Midgard.SCN");
    let before = crate::watched::Watched::load(&home, &path).unwrap();
    assert!(!before.on_all_maps());
    let mut bytes = std::fs::read(&path).unwrap();
    let saved = tot_kit::parse_sav(&bytes).unwrap();
    let units = saved.city_offset - 40 * saved.units.len();
    for (at, size, n) in [
        (units, 40, saved.units.len()),
        (saved.city_offset, 92, saved.cities.len()),
    ] {
        for record in bytes[at..at + size * n].chunks_mut(size) {
            record[4] = record[4].max(1);
        }
    }
    std::fs::write(&path, bytes).unwrap();
    let moved = crate::watched::Watched::load(&home, &path).unwrap();
    assert!(moved.on_all_maps());
    assert_eq!(moved.preflight().unwrap().civs.len(), 7);
}

/// The arena's way to open a scenario and the client's give one game for one seed: a converted file with an events file
/// of its own for the seat, and one of today's. Self-skips without the installations.
#[test]
fn the_arena_plays_the_game_the_client_shows() {
    let (Ok(tot), Ok(mge)) = (std::env::var("CIVTOT_HOME"), std::env::var("CIVMGE_HOME")) else {
        eprintln!("skipping: CIVTOT_HOME or CIVMGE_HOME unset");
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let old = scratch.path().join("home");
    let from = Path::new(&mge).join("SCENARIO/ALEXANDR");
    with_old_scenario(&old, Path::new(&tot), &from);
    let path = old.join("Old/Alexandr.scn");
    let marks = |session: &mut HumanSession| {
        let start = session.view().observation.turn;
        while session.view().observation.turn < start + 3 {
            assert_ne!(session.advance(500), 0);
        }
        let mut sum = 0;
        session.edit_world_for_tests(|w, _| sum = w.checksum());
        (session.view().observation.civ, sum)
    };
    let both = |home: &Path, path: &Path| {
        let bots = LineUp::parse("original-units-1,2=builtin-1").unwrap();
        let arena = crate::watched::Watched::load(home, path).unwrap();
        let mut session = arena.session(bots, None, 9).unwrap();
        let saves = scratch.path().join("saves");
        let mut c = Client::with_fallback(home.display().to_string(), saves, None);
        let words = [
            format!("--watch={}", path.display()),
            format!("--bots={bots}"),
        ];
        let mut words: Vec<std::ffi::OsString> = words.map(Into::into).into();
        words.push("--seed=9".into());
        let watch = start::watch_of(&mut words).unwrap().unwrap();
        c.watch_from_command(&watch).unwrap();
        let shown = marks(&mut c.loaded.as_mut().unwrap().session);
        assert_eq!(marks(&mut session), shown, "{}", path.display());
        (arena.viewer, shown)
    };
    let (viewer, plain) = both(&old, &path);
    assert!(tot_kit::old_save::old_number(&std::fs::read(&path).unwrap()).is_some());
    // An event in the first round, for that seat alone: the game is another, and still the same for both.
    let world = engine::boot(
        &crate::watched::Watched::load(&old, &path).unwrap().saved,
        0,
    );
    let first = world.turn;
    let name = world.civ_name(viewer);
    let own = format!("Events-{name}.txt");
    let event = format!("@BEGINEVENTS\n@IF\nTURN\nturn={}\n@THEN\nCHANGEMONEY\nreceiver={name}\namount=500\n@ENDIF\n@ENDEVENTS\n", first + 1);
    std::fs::write(old.join("Old").join(own), event).unwrap();
    assert_ne!(both(&old, &path).1, plain);

    let today = Path::new(&tot);
    both(today, &today.join("Scenario/Hannibal/Hannibal.scn"));
    // A file outside the installation is refused by name.
    let why = crate::watched::Watched::load(today, &path).err().unwrap();
    assert!(why.contains("is not in the installation"), "{why}");
}

/// In Constantine an `@ENDI` for `@ENDIF` runs two events together. A new game has them apart, as the original; one that was
/// saved before goes on as it was. Self-skips without the scenario.
#[test]
fn constantines_events_come_apart_in_new_games_only() {
    let path = "Scenario/ToT_Constantine/Const.scn";
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    if !Path::new(&home).join(path).is_file() {
        eprintln!("skipping: no Constantine");
        return;
    }
    let load = || crate::resources::Resources::load_scenario(Path::new(&home), path).unwrap();
    let (resources, files) = load();
    let count = |e: &Option<tot_kit::EventFile>| e.as_ref().unwrap().events.len();
    assert_eq!(count(&files.events.apart), count(&files.events.first) + 1);
    let identity = resources.scenario_identity();
    let start = || {
        let input = engine::human::ScenarioInput {
            path,
            snapshot: &files.bytes,
            rules: resources.rules.clone(),
            events: files.event_engine(),
        };
        HumanSession::scenario_initialized_current(input, 1, AiPolicy::BuiltIn1, 7, &identity)
            .unwrap()
    };
    let restore = |text: &str| {
        let (resources, files) = load();
        let source = Some((&files.bytes[..], files.event_engine()));
        HumanSession::restore_with(resources.rules, &identity, text, source).unwrap()
    };
    let before = start().checkpoint(&identity);
    assert_eq!(restore(&before).checkpoint(&identity), before);
    let mut new = start();
    new.ask_corrections().unwrap();
    let text = new.checkpoint(&identity);
    let line = text.lines().find(|l| l.contains(" corrections ")).unwrap();
    let which: u64 = line.rsplit(' ').next().unwrap().parse().unwrap();
    // The original's reading, which has them apart too, in the place of the one that did no more than that.
    let (apart, original) = (32, 134217728);
    assert_eq!(which & (apart | original), original, "{line}");
    let read = files.events_of_a_new_game().unwrap().events.len();
    assert_eq!(read, count(&files.events.apart));
    assert_eq!(restore(&text).checkpoint(&identity), text);
    // A game that was saved with the earlier one goes on with it.
    let mut between = start();
    let request = engine::human::Request {
        civ: 1,
        revision: between.view().revision,
        id: between.next_request_id().unwrap(),
        command: engine::human::Command::Corrections {
            which: which & !original | apart,
        },
    };
    between.submit(request).unwrap();
    let text = between.checkpoint(&identity);
    assert!(text.contains(&format!(" corrections {}\n", which & !original | apart)));
    assert_eq!(restore(&text).checkpoint(&identity), text);
}

/// Nothing that is told lies on the map in the usual view; in a film it does, the map shines through it, and L and M take
/// the list and the messages away.
#[test]
fn a_film_shows_the_map_through_its_words_and_hides_them() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    c.stage_w = 1365.;
    let has = |c: &Client, words: &str| {
        (c.frame().draws.iter()).any(|d| matches!(d, Draw::Text { text, .. } if text == words))
    };
    let glass = |c: &Client| {
        (c.frame().draws.iter())
            .filter(|d| matches!(d, Draw::Rect { color, .. } if color.len() == 9))
            .count()
    };
    // The map has the room of the band, up to the menu, and the list stands beside it.
    let (_, y, w, h) = c.map_rect();
    assert!(y < 40. && h > 600., "{y} {h}");
    let beside =
        |d: &Draw| matches!(d, Draw::Text { x, text, .. } if text == "Byzantines" && *x > w);
    assert!(c.frame().draws.iter().any(beside));
    assert_eq!(glass(&c), 0);
    key(&mut c, "l");
    assert!(!has(&c, "Byzantines"));
    key(&mut c, "l");
    key(&mut c, "h");
    assert!(has(&c, "Byzantines") && glass(&c) == 1);
    key(&mut c, "l");
    assert!(!has(&c, "Byzantines") && glass(&c) == 0);
    c.watch.as_mut().unwrap().show.caption = Some((1, "Something is told".into()));
    // The list of events takes the caption's place; without it the caption is there, and then nothing.
    assert!(!has(&c, "Something is told"));
    key(&mut c, "m");
    assert!(has(&c, "Something is told") && glass(&c) == 1);
    key(&mut c, "m");
    assert!(!has(&c, "Something is told") && glass(&c) == 0);
    key(&mut c, "h");
    assert!(!has(&c, "Something is told"));
}

/// Every entry in the colours of those it names, the winner of a fight first and bold.
#[test]
fn the_list_of_events_says_who_is_who() {
    use super::draw::letters;
    use super::list::Sign;
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    c.stage_w = 1365.;
    key(&mut c, "3");
    for _ in 0..4000 {
        pass(&mut c, 5.);
        if c.view().unwrap().observation.turn >= 3 {
            break;
        }
    }
    let civs: Vec<_> = (0..8).map(|civ| (civ, c.civ_words(civ))).collect();
    let list = &c.chronicle;
    let items: Vec<_> = list.all().collect();
    let turns: std::collections::BTreeSet<_> = items.iter().map(|i| i.0).collect();
    assert!(turns.len() >= 2 && items.len() <= 3 * 10, "{items:#?}");
    let (mut fights, mut taken) = (0, 0);
    for (_, item) in &items {
        // "Francs", "Franc Knights": in the Francs' own colour.
        for part in &item.parts {
            let named = civs.iter().find(|(_, (plural, _))| *plural == part.text);
            if let Some((civ, _)) = named {
                assert_eq!(part.color, letters(*civ), "{item:?}");
            }
        }
        match item.sign {
            Sign::Fight if item.then.is_none() => {
                fights += 1;
                let winner = item.civ.unwrap();
                assert!(item.parts[0].bold && item.parts[0].color == letters(winner));
                assert!(item.parts[2].color != letters(winner), "{item:?}");
            }
            Sign::Taken => {
                taken += 1;
                assert_eq!(item.parts[0].color, letters(item.civ.unwrap()));
                assert!(item.parts[1].text.starts_with(" take"), "{item:?}");
            }
            _ => {}
        }
    }
    assert!(fights > 0 && taken > 0, "{items:#?}");
}

#[test]
fn an_entry_takes_the_camera_there_and_the_wheel_goes_back() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    // Beside the map on both stages, and over a film's right edge.
    for (width, film) in [(1024., false), (1365., false), (1365., true)] {
        c.stage_w = width;
        if film != c.filming() {
            key(&mut c, "h");
        }
        let (mx, my, mw, mh) = c.map_rect();
        let (x, y, w, h) = c.list_rect().unwrap();
        assert!(x + w <= width && y >= my && y + h <= 768.);
        assert_eq!(film, x < mx + mw, "{x} {mx} {mw}");
        assert!(film || y + h <= my + mh);
        // The controls lie under it.
        let ends = c.watch_buttons().into_iter().map(|b| b.x + b.w);
        assert!(ends.fold(0., f64::max) <= width - 8.);
    }
    key(&mut c, "h");
    key(&mut c, "4");
    for _ in 0..4000 {
        pass(&mut c, 5.);
        if c.view().unwrap().observation.turn >= 6 {
            break;
        }
    }
    let list = |c: &Client| c.chronicle.back();
    let (x, y, _, h) = c.list_rect().unwrap();
    let (x, middle) = (x + 60., y + h / 2.);
    let wheel = |delta| Input::Wheel {
        x,
        y: middle,
        delta,
    };
    send(&mut c, wheel(1));
    assert_eq!(list(&c), 0, "nothing is newer than the newest");
    send(&mut c, wheel(-1));
    let back = list(&c);
    assert!(back > 0);
    // What comes meanwhile does not move the page.
    let turn = c.view().unwrap().observation.turn;
    for _ in 0..4000 {
        pass(&mut c, 5.);
        if c.view().unwrap().observation.turn >= turn + 2 {
            break;
        }
    }
    assert!(list(&c) > back);
    // Beside the list the wheel does nothing.
    let now = list(&c);
    send(
        &mut c,
        Input::Wheel {
            x: 200.,
            y: 400.,
            delta: -1,
        },
    );
    assert_eq!(list(&c), now);

    // A click on each line that is there: the game waits, and the place is in the picture.
    assert!(c.frame().advancing);
    let mut places = 0;
    let mut at = y + 4.;
    while at < y + h - 24. {
        send(&mut c, Input::Click { x, y: at });
        if let Some(place) = c.chronicle.looked_at() {
            places += 1;
            assert!(!c.frame().advancing);
            assert!(c.comfortably_in_view(place, true), "{place:?}");
        }
        at += 20.;
    }
    assert!(places > 5, "{places}");
    // The line with what is newer leads back to it, and the game goes on by the key.
    send(&mut c, Input::Click { x, y: y + h - 6. });
    assert_eq!(list(&c), 0);
    key(&mut c, " ");
    assert!(c.frame().advancing && c.chronicle.looked_at().is_none());
}

#[test]
fn names_in_an_authors_words_take_their_owners_colours() {
    use super::draw::letters;
    use super::list::coloured;
    let names = [
        ("Romans".to_string(), 1),
        ("West".to_string(), 5),
        ("West Romans".to_string(), 2),
        ("Köln".to_string(), 3),
        (String::new(), 4),
    ];
    let words = "The West Romans, not Romansch or PseudoRomans, take Köln.";
    let parts = coloured(words, &names);
    let said: String = parts.iter().map(|p| p.text.as_str()).collect();
    assert_eq!(said, words);
    let named: Vec<_> = (parts.iter())
        .filter(|p| p.color != style::text())
        .map(|p| (p.text.as_str(), p.color.as_str()))
        .collect();
    assert_eq!(named, [("West Romans", letters(2)), ("Köln", letters(3))]);
}

#[test]
fn lines_of_several_colours_keep_to_their_room() {
    let parts = [
        Part::new("West Roman WRE Legion", "#ff0000").bold(),
        Part::new(" beats Anglo-Saxon ", "#ffffff"),
        Part::new("Rome", "#00ff00"),
        Part::new("'s Archer; 12 units fall", "#ffffff"),
    ];
    let whole: String = parts.iter().map(|p| p.text.as_str()).collect();
    for room in [90., 140., 260., 900.] {
        let lines = style::wrap_parts(&parts, 15, room);
        let said: Vec<String> = (lines.iter())
            .map(|l| l.iter().map(|p| p.text.as_str()).collect())
            .collect();
        assert_eq!(said.concat(), whole);
        for line in &said {
            assert!(style::letters_width(line.trim_end(), 15) <= room, "{line}");
        }
        // A word of two colours is not broken.
        assert!(said.iter().any(|l| l.contains("Rome's")), "{said:?}");
        assert_eq!(lines.len() == 1, room == 900.);
    }
    assert!(style::wrap_parts(&[], 15, 100.).concat().is_empty());
}

fn item(sign: super::list::Sign, words: &str) -> super::list::Item {
    super::list::Item {
        each: Vec::new(),
        sign,
        civ: None,
        at: None,
        parts: vec![super::list::plain(words)],
        then: None,
        whole: None,
    }
}

#[test]
fn what_weighs_most_is_listed_in_the_order_of_the_round() {
    use super::list::Sign;
    use super::show::{list_the_others, Entries, Listed};
    let listed = |step, worth, shown, words: &str| {
        let mut item = item(Sign::Fight, words);
        item.then = Some((3, vec![super::list::plain(format!("{words}, decided"))]));
        Listed {
            step,
            item,
            worth,
            shown,
        }
    };
    let entries = || Entries {
        items: vec![
            listed(9, 50, false, "last"),
            listed(1, 40, false, "first"),
            listed(5, 1, true, "shown"),
            listed(5, 30, false, "beside"),
            listed(6, 10, false, "light"),
        ],
        order: vec![5],
        ..Entries::default()
    };
    let words = |most| {
        let shown = Beat::List(entries().items[2].item.clone());
        let mut beats = vec![Beat::Pan((1, 1), false), shown, Beat::Decide];
        list_the_others(entries(), most, &mut beats);
        let word = |b: &Beat| match b {
            Beat::List(item) => item.parts[0].text.clone(),
            Beat::Pan(..) => "pan".into(),
            _ => "decide".into(),
        };
        beats.iter().map(word).collect::<Vec<_>>()
    };
    let (first, beside, last) = ("first, decided", "beside, decided", "last, decided");
    assert_eq!(
        words(5),
        [
            "pan",
            first,
            beside,
            "shown",
            "decide",
            "light, decided",
            last
        ]
    );
    // The scene's own entry counts, and the lightest go.
    assert_eq!(words(4), ["pan", first, beside, "shown", "decide", last]);
    assert_eq!(words(3), ["pan", first, "shown", "decide", last]);
    assert_eq!(words(1), ["pan", "shown", "decide"]);
    assert_eq!(words(0), ["pan", "shown", "decide"]);
}

#[test]
fn an_entry_of_several_attacks_is_decided_by_the_last_that_is_told() {
    use super::show::{attacker_wins, Entries};
    let entries = Entries {
        battles: [(2, 0), (4, 1), (7, 0), (9, 0)].into(),
        ..Entries::default()
    };
    // The one at 9 is not told.
    let told = [2, 4, 7];
    assert!(!entries.last_of(2, &told));
    assert!(entries.last_of(4, &told) && entries.last_of(7, &told));

    assert!(attacker_wins(8, 1, 1, true), "the city is his");
    assert!(!attacker_wins(8, 1, 1, false));
    assert!(!attacker_wins(2, 1, 1, false), "as many on both sides");
    assert!(attacker_wins(2, 1, 2, false) && attacker_wins(3, 3, 3, false));
}

#[test]
fn cities_weigh_more_than_treaties_and_those_more_than_fights() {
    use super::show::{worth, EventKind, Fight};
    let fight = Fight {
        attacker: (1, 2),
        defender: (2, 2),
        from: (1, 1),
        at: (2, 2),
        won: true,
        fell: 1,
    };
    let city = EventKind::City(Some(1), Some(2), "Roma".into());
    let pact = EventKind::Pact(1, 2, Standing::War);
    let fight = EventKind::Battle(fight, Vec::new());
    let army = EventKind::Army(1, 5, "Roma".into());
    let order = [
        worth(&city, 12, true),
        worth(&city, 12, false),
        worth(&pact, 3, false),
        worth(&fight, 4, true),
        worth(&army, 2, true),
        worth(&fight, 4, false),
        worth(&army, 2, false),
    ];
    assert!(order.is_sorted_by(|a, b| a > b), "{order:?}");
    let most = Speed::ALL.map(|s| s.0.entries());
    assert!(most.is_sorted_by(|a, b| a > b) && most[3] > 0, "{most:?}");
}

#[test]
fn the_list_keeps_the_readers_place_and_its_ends() {
    use super::list::{Chronicle, Sign};
    let mut list = Chronicle::default();
    list.scroll(5);
    assert_eq!(list.back(), 0);
    for n in 0..10 {
        list.push("Turn 1", item(Sign::Event, &n.to_string()));
    }
    assert_eq!(list.back(), 0, "at the newest it stays there");
    list.scroll(3);
    list.push("Turn 2", item(Sign::Event, "ten"));
    assert_eq!(list.back(), 4);
    list.scroll(100);
    assert_eq!(list.back(), 10, "the oldest stays in the picture");
    list.scroll(isize::MIN);
    assert_eq!(list.back(), 0);
    // Only the fight that is open is decided.
    let mut fight = item(Sign::Fight, "they attack");
    fight.then = Some((2, vec![super::list::plain("they win")]));
    list.push("Turn 2", fight.clone());
    list.push("Turn 2", fight);
    list.push("Turn 2", item(Sign::March, "others march"));
    list.decide();
    let last: Vec<_> = (list.all().skip(11))
        .map(|(_, i)| (i.civ, i.parts[0].text.as_str(), i.then.is_none()))
        .collect();
    assert_eq!(
        last,
        [
            (None, "they attack", false),
            (Some(2), "they win", true),
            (None, "others march", true)
        ]
    );
    for n in 0..6000 {
        list.push("Turn 3", item(Sign::Event, &n.to_string()));
    }
    assert_eq!(list.all().count(), 5000);
    assert_eq!(list.all().last().unwrap().1.parts[0].text, "5999");
}

/// Each turn's heading once, over its entries; the entry under the pointer is the one that is taken.
#[test]
fn a_click_takes_the_entry_under_it() {
    use super::list::Sign;
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    c.stage_w = 1365.;
    c.chronicle = Default::default();
    for n in 0..40_u16 {
        let mut entry = item(Sign::Event, &format!("entry {n}"));
        entry.at = Some((40 + n, 60 + n % 2));
        c.chronicle.push(&format!("Turn {}", n / 3), entry);
    }
    let (x, top, _, high) = c.list_rect().unwrap();
    let lines = |c: &Client| -> Vec<(f64, String)> {
        let mut draws = Vec::new();
        c.list_draw(&mut draws);
        (draws.iter())
            .filter_map(|d| match d {
                Draw::Words { y, parts, .. } => Some((*y, parts[0].text.clone())),
                Draw::Text { y, text, .. } => Some((*y, text.clone())),
                _ => None,
            })
            .collect()
    };
    for back in [0, 7] {
        c.scroll_list(back);
        let mut shown = lines(&c);
        shown.retain(|l| !l.1.starts_with('▼'));
        assert!(shown.iter().all(|l| l.0 >= top && l.0 < top + high));
        shown.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(shown[0].1.starts_with("Turn "), "{shown:?}");
        let mut turn = String::new();
        for (_, words) in &shown {
            match words.strip_prefix("entry ") {
                Some(n) => assert_eq!(turn, format!("Turn {}", n.parse::<u16>().unwrap() / 3)),
                None => {
                    assert_ne!(turn, *words, "one heading a turn");
                    turn = words.clone();
                }
            }
        }
        let last = format!("entry {}", 39 - back);
        assert_eq!(shown.last().map(|l| l.1.clone()), Some(last));
        for (y, words) in &shown {
            let Some(n) = words.strip_prefix("entry ") else {
                continue;
            };
            let n: u16 = n.parse().unwrap();
            send(
                &mut c,
                Input::Click {
                    x: x + 50.,
                    y: y + 4.,
                },
            );
            let list = &c.chronicle;
            assert_eq!(list.looked_at(), Some((40 + n, 60 + n % 2)));
            assert!(c.watch.as_ref().unwrap().paused);
        }
    }
}

/// The way to a turn lists what weighs most of each round, under its own turn, and as much as the fastest speed does.
#[test]
fn the_way_to_a_turn_fills_the_list() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let arrive = |c: &mut Client, turn| {
        c.watch_go(super::jump::Goal::Turn(turn)).unwrap();
        for _ in 0..4000 {
            pass(c, 5.);
            if !c.travelling() {
                return;
            }
        }
        panic!("{}", c.status);
    };
    let turns = |c: &Client| -> Vec<(String, usize)> {
        let mut out: Vec<(String, usize)> = Vec::new();
        for (turn, item) in c.chronicle.all() {
            let turn = turn.rsplit("Turn ").next().unwrap();
            if out.last().is_none_or(|l| l.0 != turn) {
                out.push((turn.into(), 0));
            }
            // The scenario's own messages are all there.
            let own = item.sign != super::list::Sign::Event;
            out.last_mut().unwrap().1 += usize::from(own);
            assert!(item.then.is_none(), "{item:?}");
        }
        out
    };
    arrive(&mut c, 6);
    let there = turns(&c);
    let named: Vec<_> = there.iter().map(|t| t.0.as_str()).collect();
    assert_eq!(named, ["0", "1", "2", "3", "4", "5"]);
    let most = Speed::Fastest.entries();
    assert!(there.iter().all(|t| (1..=most).contains(&t.1)), "{there:?}");
    // Back: the game is played anew, and so is its list.
    arrive(&mut c, 3);
    assert_eq!(turns(&c), there[..3]);
}

/// Several fights of one entry are told in a scene: the entry comes with the first, and not again among the others.
#[test]
fn a_scene_shows_an_entry_once() {
    use super::list::Sign;
    use super::show::{list_the_others, Entries, Event, EventKind, Fight, Listed};
    let fight = |step| Event {
        step,
        at: (4, 4),
        weight: 4,
        kind: EventKind::Battle(
            Fight {
                attacker: (1, 2),
                defender: (2, 2),
                from: (3, 3),
                at: (4, 4),
                won: true,
                fell: 1,
            },
            Vec::new(),
        ),
    };
    let mut entries = Entries {
        items: vec![Listed {
            step: 2,
            item: item(Sign::Fight, "both fights"),
            worth: 60,
            shown: false,
        }],
        battles: [(2, 0), (5, 0)].into(),
        ..Entries::default()
    };
    let mut beats: Vec<Beat> = entries.show(&fight(2)).into_iter().collect();
    beats.extend(entries.show(&fight(5)));
    list_the_others(entries, 9, &mut beats);
    assert!(matches!(beats[..], [Beat::List(_)]), "{beats:?}");
}

/// At the fastest speed a round brings only entries for the list. Once they are in it the result of a deadline has its
/// moment, however fast the machine plays the next round.
#[test]
fn the_game_waits_until_the_entries_are_listed() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    key(&mut c, "4");
    for _ in 0..4000 {
        pass(&mut c, 5.);
        let beats = &show(&c).beats;
        if !beats.is_empty() && beats.iter().all(|b| matches!(b, Beat::List(_))) {
            break;
        }
    }
    assert!(!show(&c).idle(), "a round brings entries");
    let (before, listed) = (revision(&c), c.chronicle.all().count());
    pass(&mut c, 5.);
    assert!(show(&c).idle(), "nothing is played in the same tick");
    assert_eq!(revision(&c), before);
    assert!(c.chronicle.all().count() > listed);
    pass(&mut c, 5.);
    assert!(revision(&c) > before);
}

/// The result has no time of its own: at every speed and in a film it stands until it is answered.
#[test]
fn the_result_stays_until_it_is_answered() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let result = |c: &mut Client| {
        c.open(Modal::Ending(crate::client::ending::Screen {
            foot: None,
            title: "Scenario complete",
            words: Vec::new(),
            lines: vec![(false, "The scenario is over.".into())],
            keep: Some(("Stop here [Esc]".into(), "Play on [Enter]".into())),
        }));
        // As the real one is opened.
        c.focus_button = 1;
        send(c, Input::Tick);
    };
    for film in [false, true] {
        for speed in ["1", "2", "3", "4"] {
            key(&mut c, speed);
            if film != c.filming() {
                key(&mut c, "h");
            }
            result(&mut c);
            let held = revision(&c);
            for _ in 0..5 {
                pass(&mut c, 100.);
            }
            assert!(matches!(c.modal, Some(Modal::Ending(_))), "{speed} {film}");
            assert_eq!(revision(&c), held);
            assert!(!c.frame().advancing);
            let labels: Vec<String> = c.buttons().into_iter().map(|b| b.label).collect();
            assert_eq!(labels, ["Stop here [Esc]", "Play on [Enter]"]);
            key(&mut c, "Enter");
            assert!(c.modal.is_none() && c.frame().advancing, "{}", c.status);
            result(&mut c);
            key(&mut c, "Escape");
            assert!(c.modal.is_none() && !c.frame().advancing, "{}", c.status);
        }
    }
}

/// The hand has the camera while it holds the map, and where it lets go the camera stays for that scene.
#[test]
fn a_watched_map_is_dragged_and_zoomed() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    let mut glides = 0;
    for film in [false, true] {
        if film {
            key(&mut c, "h");
        }
        for _ in 0..400 {
            pass(&mut c, 0.3);
            if c.glides_for_tests() {
                break;
            }
        }
        glides += usize::from(c.glides_for_tests());
        let pan = |dx, held| Input::Pan { dx, dy: 0., held };
        send(&mut c, pan(-20., true));
        let there = c.pan;
        for _ in 0..40 {
            pass(&mut c, 0.3);
            assert_eq!(c.pan, there, "the hand holds it");
        }
        send(&mut c, pan(0., false));
        // The camera goes on with its own way later.
        let mut moved = false;
        for _ in 0..4000 {
            pass(&mut c, 0.3);
            moved |= c.pan != there;
            if moved {
                break;
            }
        }
        assert!(
            moved,
            "film {film} held {} paused {}: {}",
            c.held(),
            !c.watch_running(),
            c.status
        );
        // Paused, it stays.
        key(&mut c, " ");
        let hand = c.frame().hand.unwrap();
        let (x, y) = (hand.map.0 + 300., hand.map.1 + 300.);
        let zoom = c.zoom;
        let tile = |c: &Client| ((x - c.pan.0) / c.zoom, (y - c.pan.1) / c.zoom);
        let before = tile(&c);
        send(&mut c, Input::Zoom { x, y, by: 1 });
        assert!(c.zoom > zoom);
        let after = tile(&c);
        assert!((before.0 - after.0).abs() < 2. && (before.1 - after.1).abs() < 2.);
        send(&mut c, Input::Zoom { x, y, by: -1 });
        assert_eq!(c.zoom, zoom);
        if let Some((x, y, ..)) = c.list_rect() {
            assert_eq!(hand.at(x + 9., y + 9.), None, "the list's own");
        }
        key(&mut c, " ");
    }
    assert!(glides > 0);
}

/// Its list can be made wider, its map has scroll bars, and Shift+H is its film.
#[test]
fn a_watched_games_bars_move_and_go_away() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path()) else {
        return;
    };
    for stage in [1024., 1365., 1792.] {
        c.stage_w = stage;
        let usual = c.side().unwrap().1;
        let hand = c.frame().hand.unwrap();
        assert!(hand.borders[0].is_none() && hand.borders[1].is_some());
        assert!(hand.bars.iter().all(Option::is_some));
        for (to, wider) in [(400., 0.), (stage, 0.), (stage - 8. - usual - 60., 60.)] {
            let border = |to| Input::Border {
                side: true,
                to,
                done: true,
            };
            send(&mut c, border(Some(to)));
            let (x, w) = c.side().unwrap();
            assert!(w >= usual + wider, "{stage} {w}");
            let (mx, _, mw, _) = c.map_rect();
            assert!(mx + mw < x && mw >= 400., "{stage} {mw}");
            let ends = c.watch_buttons().into_iter().map(|b| b.y);
            let map = c.map_rect();
            assert!(ends.fold(768., f64::min) >= map.1 + map.3 + bars::BAR);
            send(&mut c, border(None));
            assert_eq!(c.side().unwrap().1, usual);
        }
        key(&mut c, "Shift+h");
        assert!(c.filming() && !c.alone());
        assert_eq!(c.frame().hand.unwrap().bars, [None, None]);
        key(&mut c, "Shift+h");
        assert!(!c.filming());
    }
}
