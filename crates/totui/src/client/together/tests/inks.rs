//! What a game keeps in colours follows the scheme: a move of the panel, an entry of the list, the pictures of a battle. Every
//! letter on the screen has an ink of the scheme that is on, whatever was told under another.
use super::super::super::schemes::{fixed, Scheme, SCHEMES};
use super::*;

/// Every ink of letters in what the person sees now that is none of this scheme's, with its words.
fn foreign(c: &Client, s: &Scheme, fight: bool, what: &str, out: &mut BTreeSet<String>) -> usize {
    let frame = c.frame();
    let mut all: Vec<&Draw> = frame.draws.iter().collect();
    all.extend(frame.tips.iter().flat_map(|t| &t.draws));
    all.extend(frame.lit.iter().flat_map(|t| &t.draws));
    // The pictures of a battle are made once, in the scheme that is on then, and gone in a moment.
    let play = frame.play.as_deref().filter(|_| fight);
    if let Some(p) = play {
        let pictures = p.scenes.iter().flat_map(|s| &s.pictures).chain(&p.after);
        all.extend(pictures.flat_map(|p| &p.draws));
        all.extend(p.scenes.iter().flat_map(|s| &s.draws));
    }
    // The civilizations' own colours, the letters on their plates, and what stands on a picture or on the map.
    let own: Vec<String> = (0..8).map(watch::color).map(String::from).collect();
    // The sign of a city that counts is painted on the map as well.
    let on_pictures = [
        SCHEMES[0].on_primary,
        fixed::WHITE,
        fixed::BLACK,
        fixed::FOE,
        fixed::TOWN_EDGE,
    ];
    let roles = s.all();
    let known = |ink: &str| {
        roles.iter().any(|r| r.1 == ink)
            || s.civs.contains(&ink)
            || on_pictures.contains(&ink)
            || fixed::SIGN.contains(&ink)
            || fixed::QUIET.iter().any(|q| q.1 == ink)
            || own.iter().any(|o| o == ink)
    };
    let mut seen = 0;
    let mut look = |words: &str, ink: &str| {
        seen += 1;
        if !words.trim().is_empty() && !known(ink) {
            let whose = SCHEMES[0].all().into_iter().filter(|r| r.1 == ink);
            let whose: Vec<_> = whose.map(|r| r.0).take(3).collect();
            out.insert(format!(
                "{}: {ink} (dark {}) {what}: {words}",
                s.name,
                whose.join("/")
            ));
        }
    };
    for d in all {
        match d {
            Draw::Text { text, color, .. } => look(text, color),
            // With an edge they stand on the map, which is the same in every scheme.
            Draw::Words {
                parts, edge: false, ..
            } => {
                parts.iter().for_each(|p| look(&p.text, &p.color));
            }
            _ => {}
        }
    }
    seen
}

/// In this scheme the game is played.
const LIGHT: usize = 1;

#[test]
fn all_that_is_kept_follows_the_scheme() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(mut c) = rome(scratch.path(), 26234, true) else {
        return;
    };
    c.stage_w = 1366.;
    c.enhancements.colours = SCHEMES[LIGHT].name.into();
    assert!(SCHEMES[LIGHT].light);
    let (mut out, mut seen) = (BTreeSet::new(), 0);
    let mut look = |c: &mut Client, what: &str| {
        // The dark one is what is kept: in it nothing can be seen to be wrong.
        for (n, scheme) in SCHEMES.iter().enumerate().skip(1) {
            c.enhancements.colours = scheme.name.into();
            seen += foreign(c, scheme, n == LIGHT, what, &mut out);
            assert_eq!(c.scheme_on(), n);
        }
        c.enhancements.colours = SCHEMES[LIGHT].name.into();
    };
    until_it_asks(&mut c);
    while !waiting(&c).words.matters.contains(&Matter::Attack) {
        assert!(!c.proposes_the_end(), "a seed without an attack");
        look(&mut c, "a proposal");
        yes(&mut c);
        until_it_asks(&mut c);
    }
    c.together.as_mut().unwrap().stopped = Some("This is not in the plan.".into());
    look(&mut c, "an attack is asked");
    for what in [Do::Configure, Do::More, Do::Remark] {
        c.together_does(what).unwrap();
        look(&mut c, "a box of the panel");
        key(&mut c, "Escape");
    }
    key(&mut c, "Shift+l");
    assert!(until_the_plan(&mut c));
    look(&mut c, "the plan");
    for n in 0..6 {
        c.plan_scroll(4);
        if let Some(row) = c.plan().unwrap().rows.get(n * 7).map(|_| n * 7) {
            c.choose_row(row);
        }
        look(&mut c, "the plan");
    }
    // It plays, then the others: moves, heaps, fights and what came of them, and the words of the game.
    (c.teller.hurry, c.stops.pace) = (false, teller::Pace::default());
    let begun = turn(&c);
    let_play(&mut c, Span::Always);
    let (mut told, mut fights, mut silence) = (0, 0, Silence::new());
    while turn(&c) < begun + 2 {
        silence.heed(&c);
        let now = c
            .last_deed()
            .map_or(0, |d| d.told * 2 + u64::from(!d.came.is_empty()));
        if now != told || c.play_for_tests().is_some() || c.modal.is_some() {
            told = now;
            fights += usize::from(c.play_for_tests().is_some());
            look(&mut c, "while it plays");
        }
        c.shown_move = None;
        if let Some(t) = &mut c.together {
            t.boxed = t.boxed.map(|b| b - Duration::from_secs(9));
        }
        c.teller.hurry_up();
        send(&mut c, Input::Tick);
    }
    key(&mut c, " ");
    for _ in 0..12 {
        key(&mut c, "Backspace");
        look(&mut c, "looked back");
    }
    c.modal = None;
    c.action(Action::Messages).unwrap();
    look(&mut c, "all messages");
    c.modal = None;
    assert!(fights > 0, "no battle was shown");
    assert!(seen > 20_000, "{seen} looked at");
    assert!(
        out.is_empty(),
        "{} inks:\n{}",
        out.len(),
        out.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}

/// A watched game keeps its list and captions in the same way.
#[test]
fn a_watched_game_follows_the_scheme_too() {
    let Some(home) = home() else { return };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = Client::with_fallback(home, scratch.path().join("saves"), None);
    c.enhancements.colours = SCHEMES[LIGHT].name.into();
    c.pick_scenario(ROME).unwrap();
    c.action(Action::WatchScenario).unwrap();
    assert!(c.watching(), "{}", c.status);
    let (mut out, mut seen) = (BTreeSet::new(), 0);
    let begun = turn(&c);
    for n in 0..60_000 {
        if turn(&c) >= begun + 2 {
            break;
        }
        send(&mut c, Input::Tick);
        if n % 150 == 0 {
            c.stage_w = if n % 300 == 0 { 1024. } else { 1366. };
            for scheme in SCHEMES.iter().skip(1) {
                c.enhancements.colours = scheme.name.into();
                seen += foreign(&c, scheme, false, "watched", &mut out);
            }
            c.enhancements.colours = SCHEMES[LIGHT].name.into();
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    assert!(seen > 5_000, "{seen} looked at");
    assert!(
        out.is_empty(),
        "{} inks:\n{}",
        out.len(),
        out.iter().take(40).cloned().collect::<Vec<_>>().join("\n")
    );
}
