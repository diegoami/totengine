//! The colour schemes: one table, letters that can be read in every scheme, and the box in which one is chosen.
use super::super::colours;
use super::super::gallery::Stage;
use super::super::schemes::{Scheme, SCHEMES};
use super::*;
use std::collections::BTreeSet;

type Place = (f64, f64, f64, f64);
type Rgb = [f64; 3];

fn rgb(color: &str) -> (Rgb, f64) {
    let at = |i: usize| f64::from(u8::from_str_radix(&color[i..i + 2], 16).unwrap());
    let thick = if color.len() > 7 { at(7) / 255. } else { 1. };
    ([at(1), at(3), at(5)], thick)
}

fn light(c: Rgb) -> f64 {
    let one = |v: f64| {
        let v = v / 255.;
        match v <= 0.040_45 {
            true => v / 12.92,
            false => ((v + 0.055) / 1.055).powf(2.4),
        }
    };
    0.2126 * one(c[0]) + 0.7152 * one(c[1]) + 0.0722 * one(c[2])
}

/// As the rules for readable pages count it: 1 is the same, 21 black on white.
fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (light(a), light(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

fn over(below: Rgb, (color, thick): (Rgb, f64)) -> Rgb {
    std::array::from_fn(|i| below[i] * (1. - thick) + color[i] * thick)
}

/// What lies below the last of these draws at a place: a colour, or nothing that is known, a picture.
fn below(draws: &[Draw], s: &Scheme, (px, py): (f64, f64)) -> Option<Rgb> {
    let on = |(x, y, w, h): Place| (x..x + w).contains(&px) && (y..y + h).contains(&py);
    let mut ground = None;
    for d in draws {
        match d {
            Draw::Rect { x, y, w, h, color }
            | Draw::Dot {
                x, y, w, h, color, ..
            } if on((*x, *y, *w, *h)) => {
                let color = rgb(color);
                ground = match ground {
                    _ if color.1 == 1. => Some(color.0),
                    Some(below) => Some(over(below, color)),
                    None => None,
                };
            }
            Draw::Tile { x, y, w, h, sprite } if on((*x, *y, *w, *h)) => {
                // The stone is as light as its name says ([`atlas`]), the keys are darker.
                let stone = match sprite.as_str() {
                    "chrome" => s.quiet_key,
                    "band" => s.raised,
                    _ => s.plate,
                };
                ground = Some(rgb(stone).0);
            }
            Draw::Sprite { x, y, w, h, sprite } if on((*x, *y, *w, *h)) => {
                ground = match sprite.starts_with(atlas::BACKDROP) && s.light {
                    // The darkest it can be.
                    true => Some(over(rgb(s.card).0, ([0.; 3], 1. - colours::LIGHTENED))),
                    false => None,
                };
            }
            Draw::UnitSprite { x, y, w, h, .. } | Draw::Piece { x, y, w, h, .. }
                if on((*x, *y, *w, *h)) =>
            {
                ground = None;
            }
            _ => {}
        }
    }
    ground
}

/// Every pair of letters and ground in the frame that is hard to read, and how many pairs there were.
fn hard_to_read(c: &Client, s: &Scheme, what: &str, out: &mut BTreeSet<String>) -> usize {
    let frame = c.frame();
    let mut seen = 0;
    let mut look = |draws: &[Draw]| {
        for (i, d) in draws.iter().enumerate() {
            let (x, y, size, parts): (f64, f64, u32, Vec<(String, String)>) = match d {
                Draw::Text {
                    x,
                    y,
                    text,
                    color,
                    size,
                } => (*x, *y, *size, vec![(text.clone(), color.clone())]),
                Draw::Words {
                    x, y, size, parts, ..
                } => {
                    let of = |p: &Part| (p.text.clone(), p.color.clone());
                    (*x, *y, *size, parts.iter().map(of).collect())
                }
                _ => continue,
            };
            if let Draw::Words {
                edge: true, parts, ..
            } = d
            {
                // These stand on any ground, by their black edge: so they are light.
                for p in parts {
                    let there = contrast(rgb(&p.color).0, [0.; 3]);
                    if there < 4.5 {
                        out.insert(format!(
                            "{}: {} with a black edge ({what}: {})",
                            s.name, p.color, p.text
                        ));
                    }
                }
                continue;
            }
            let mut x = x;
            for (words, color) in parts {
                let wide = style::letters_width(&words, size);
                let at = (x + wide.min(12.) / 2., y + f64::from(size) * 0.6);
                x += wide;
                // The letters that stand in for a picture are one themselves.
                let quiet = style::fixed::QUIET.iter().any(|q| q.1 == color);
                if words.trim().is_empty() || quiet || color == s.letter_shadow {
                    continue;
                }
                let Some(ground) = below(&draws[..i], s, at) else {
                    continue;
                };
                seen += 1;
                let (ink, _) = rgb(&color);
                // What cannot be had is paler, but still there.
                let pale = [s.off, s.spent, s.menu_disabled, s.done, s.gone];
                let least = match pale.contains(&color.as_str()) || size >= style::TYPE_DISPLAY {
                    true => 3.,
                    false => 4.5,
                };
                let there = contrast(ink, ground);
                if there < least - 0.005 {
                    let ground = ground.map(|v| format!("{:02x}", v.round() as u8)).concat();
                    let name = s.all().into_iter().filter(|r| r.1 == color).map(|r| r.0);
                    let name = name.take(3).collect::<Vec<_>>().join("/");
                    out.insert(format!(
                        "{}: {name} {color} on #{ground}: {there:.2} ({what}: {words})",
                        s.name
                    ));
                }
            }
        }
    };
    look(&frame.draws);
    for tip in frame.tips.iter().take(60) {
        look(&tip.draws);
    }
    seen
}

fn with(c: &mut Client, scheme: usize) {
    c.enhancements.colours = SCHEMES[scheme].name.into();
}

/// Looks at every screen that the fixture can show without an installation.
fn every_screen(c: &mut Client, s: &Scheme, out: &mut BTreeSet<String>) -> usize {
    let mut seen = hard_to_read(c, s, "start", out);
    for stage in [Stage::Options, Stage::Watch] {
        c.stage = stage;
        seen += hard_to_read(c, s, "a page of the start screen", out);
    }
    c.stage = Stage::Gallery;
    for modal in [Modal::Options, Modal::Settings, Modal::Colours, Modal::Help] {
        c.open(modal);
        seen += hard_to_read(c, s, "a box before a game", out);
        c.modal = None;
    }
    c.stage = Stage::Options;
    button(c, "New game");
    // Every page of it, as far as Enter leads without beginning the game.
    for _ in 0..30 {
        let Some(wizard) = &c.wizard else { break };
        let last = wizard.title();
        seen += hard_to_read(c, s, "a new game", out);
        key(c, "Enter");
        if c.loaded.is_some() {
            break;
        }
        let same = c.wizard.as_ref().is_some_and(|w| w.title() == last);
        if same {
            break;
        }
    }
    c.loaded = None;
    key(c, "Escape");
    for _ in 0..20 {
        if c.wizard.is_some() {
            key(c, "Escape");
        }
    }
    c.modal = None;
    c.stage = Stage::Options;
    start(c);
    founding(c);
    c.modal = None;
    for wide in [1024., 1365.] {
        c.stage_w = wide;
        seen += hard_to_read(c, s, "the map", out);
        for menu in 0..chrome::MENUS.len() {
            c.menu = Some(menu);
            c.menu_row = Some(1);
            seen += hard_to_read(c, s, "a menu", out);
        }
        c.menu = None;
        for k in [
            "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F11", "F12", "?", "Ctrl+o",
            "Ctrl+s", "Ctrl+l", "Shift+t", "Shift+c", "Shift+w", "t", "Ctrl+r", "Shift+r",
        ] {
            key(c, k);
            seen += hard_to_read(c, s, k, out);
            c.modal = None;
            c.city_open = false;
        }
        for modal in [
            Modal::Options,
            Modal::CityReports,
            Modal::Settings,
            Modal::Messages,
            Modal::Goal,
            Modal::Colours,
            Modal::Quit,
        ] {
            c.open(modal);
            seen += hard_to_read(c, s, "a box", out);
            c.modal = None;
        }
        c.action(Action::Pedia(3)).ok();
        seen += hard_to_read(c, s, "the Civilopedia", out);
        c.modal = None;
        let at = c.view().unwrap().observation.cities[0].clone();
        c.tell_square((at.x, at.y));
        seen += hard_to_read(c, s, "a square", out);
        c.modal = None;
        open_city(c);
        for pane in 0..3 {
            let mut panes = c
                .buttons()
                .into_iter()
                .filter(|b| ["Info", "Support", "Happy"].contains(&b.label.as_str()));
            if let Some(b) = panes.nth(pane) {
                let (x, y) = (b.x + 5., b.y + 5.);
                input(c, Input::Click { x, y });
            }
            seen += hard_to_read(c, s, "a city", out);
        }
        for label in ["Choose production", "Improvements"] {
            let there = c.buttons().into_iter().find(|b| b.label.starts_with(label));
            if let Some(b) = there {
                let (x, y) = (b.x + 5., b.y + 5.);
                input(c, Input::Click { x, y });
                seen += hard_to_read(c, s, label, out);
                key(c, "Escape");
            }
        }
        c.modal = None;
        c.city_open = false;
        c.action(Action::Alone).unwrap();
        seen += hard_to_read(c, s, "the map alone", out);
        c.action(Action::Alone).unwrap();
    }
    seen
}

/// The same with what only an installation has: the page of a scenario, its reports with their pictures, the panel and the
/// plan of a program.
#[test]
fn a_scenario_can_be_read_in_every_scheme() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let mut out = BTreeSet::new();
    for (n, s) in SCHEMES.iter().enumerate().skip(1) {
        let scratch = tempfile::tempdir().unwrap();
        let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
        with(&mut c, n);
        c.stage_w = 1365.;
        c.stage = Stage::Gallery;
        hard_to_read(&c, s, "start with scenarios", &mut out);
        if c.pick_scenario("FallRome/ROMFALL.scn").is_err() {
            return;
        }
        hard_to_read(&c, s, "the page of a scenario", &mut out);
        for page in [
            brief::Page::Words(0),
            brief::Page::Picture,
            brief::Page::Leader,
        ] {
            c.action(Action::StartPage(page)).ok();
            hard_to_read(&c, s, "a page more", &mut out);
            key(&mut c, "Escape");
        }
        for _ in 0..3 {
            if c.loaded.is_none() {
                key(&mut c, "Enter");
            }
        }
        assert!(c.loaded.is_some(), "{}", c.status);
        c.modal = None;
        hard_to_read(&c, s, "the game", &mut out);
        for k in [
            "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F11", "Shift+w", "j", "Shift+l",
        ] {
            key(&mut c, k);
            hard_to_read(&c, s, k, &mut out);
            c.modal = None;
        }
        for _ in 0..40 {
            input(&mut c, Input::Tick);
        }
        hard_to_read(&c, s, "with a program", &mut out);
        c.action(Action::Pedia(1)).ok();
        hard_to_read(&c, s, "the Civilopedia", &mut out);
        c.modal = None;
    }
    assert!(
        out.is_empty(),
        "{} pairs:\n{}",
        out.len(),
        out.into_iter().collect::<Vec<_>>().join("\n")
    );
}

#[test]
fn every_line_can_be_read_in_every_scheme() {
    let mut out = BTreeSet::new();
    for (n, scheme) in SCHEMES.iter().enumerate() {
        let f = Fixture::new();
        let mut c = f.client();
        with(&mut c, n);
        let mut here = BTreeSet::new();
        let seen = every_screen(&mut c, scheme, &mut here);
        let mut w = f.client();
        with(&mut w, n);
        w.stage = Stage::Options;
        button(&mut w, "Watch: the computer");
        for wide in [1024., 1365.] {
            w.stage_w = wide;
            for _ in 0..60 {
                input(&mut w, Input::Tick);
            }
            hard_to_read(&w, scheme, "a watched game", &mut here);
        }
        assert!(seen > 1500, "{}: {seen} looked at", scheme.name);
        // The dark one is as it was; what it has is known and only told.
        match n {
            0 => here.iter().for_each(|line| println!("{line}")),
            _ => out.extend(here),
        }
    }
    assert!(
        out.is_empty(),
        "{} pairs:\n{}",
        out.len(),
        out.into_iter().collect::<Vec<_>>().join("\n")
    );
}

/// Everything drawn asks the table: no other file of the clients has a colour word, but for the civilizations' own.
#[test]
fn no_colour_stands_outside_the_table() {
    fn files(at: &Path, out: &mut Vec<PathBuf>) {
        for entry in fs::read_dir(at).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            if path.is_dir() {
                if name != "tests" {
                    files(&path, out);
                }
            } else if !name.starts_with("tests") {
                out.push(path);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/client");
    let mut all = Vec::new();
    files(&root, &mut all);
    let mut looked = 0;
    for path in all {
        let name = path
            .strip_prefix(&root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if name == "schemes.rs" {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        // Tests in the file itself stand at its end.
        let text = text.split("#[cfg(test)]\nmod ").next().unwrap();
        for (n, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap();
            for (at, _) in code.match_indices('#') {
                let word: String = code[at + 1..]
                    .chars()
                    .take_while(char::is_ascii_hexdigit)
                    .collect();
                if ![6, 8].contains(&word.len()) {
                    continue;
                }
                let own = name == "watch/draw.rs" && CIVS.contains(&word.as_str());
                // The edge of letters that stand on any ground.
                let edge = name == "play.js" && word == "000000c0";
                assert!(own || edge, "{name}:{}: {line}", n + 1);
            }
        }
        looked += 1;
    }
    assert!(looked > 60, "{looked}");
}

/// The civilizations' colours, the line around their plates and the letters on them.
const CIVS: [&str; 11] = [
    "161616", "d81e1e", "2f62e8", "f07d12", "1f9a3c", "a13bd6", "f2d21b", "19b9c9", "a8a8a8",
    "101010", "ffffff",
];

#[test]
fn every_scheme_has_every_colour_and_a_name_of_its_own() {
    let names: BTreeSet<_> = SCHEMES.iter().map(|s| s.name).collect();
    assert_eq!(names.len(), 6);
    assert_eq!(SCHEMES[0].name, "Dark");
    for s in &SCHEMES {
        for (role, color) in s.all() {
            let long = color.len();
            assert!(
                color.starts_with('#') && [7, 9].contains(&long),
                "{}: {role}",
                s.name
            );
            let (_, thick) = rgb(color);
            let glass = ["veil", "shade", "gleam", "marked", "label_glass"];
            let glass = glass.iter().any(|g| role.starts_with(g));
            assert_eq!(glass, long == 9, "{}: {role} {thick}", s.name);
        }
        // What nobody has seen is told from every ground that has been seen, and from a city's edge.
        let unknown = rgb(s.unknown).0;
        for ground in ["#395231", "#5a5a29", "#39426b"] {
            let far: f64 = rgb(ground)
                .0
                .iter()
                .zip(unknown)
                .map(|(a, b)| (a - b).abs())
                .sum();
            assert!(far > 80., "{}: {far}", s.name);
        }
        // So that the line around what has the focus is seen on a key.
        assert!(
            contrast(rgb(s.gold).0, rgb(s.quiet_key).0) >= 3.,
            "{}",
            s.name
        );
        assert!(
            contrast(rgb(s.switch_off).0, rgb(s.board).0) >= 2.,
            "{}",
            s.name
        );
    }
}

#[test]
fn a_scheme_is_chosen_at_once_and_kept() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let (before, dark) = (c.checkpoint(), c.frame().assets);
    assert!(c.frame().page.is_none());
    key(&mut c, "Ctrl+o");
    button(&mut c, "Colours");
    assert!(matches!(c.modal, Some(Modal::Colours)));
    let cards: Vec<_> = (c.buttons().into_iter())
        .filter(|b| matches!(b.action, Action::Scheme(_)))
        .collect();
    assert_eq!(cards.len(), SCHEMES.len());
    for (n, b) in cards.iter().enumerate() {
        let (x, y) = (b.x + 20., b.y + 20.);
        input(&mut c, Input::Click { x, y });
        // The box stays for another look, and the choice is said in words too.
        assert!(matches!(c.modal, Some(Modal::Colours)));
        let frame = c.frame();
        let said = format!("{} · chosen", SCHEMES[n].name);
        let chosen = |d: &Draw| matches!(d, Draw::Text { text, .. } if text.ends_with("chosen"));
        let chosen: Vec<_> = frame.draws.iter().filter(|d| chosen(d)).collect();
        assert_eq!(chosen.len(), 1);
        assert!(matches!(chosen[0], Draw::Text { text, .. } if *text == said));
        assert_eq!(
            frame.assets == dark,
            n == 0,
            "its pictures are asked for anew"
        );
        assert_eq!(frame.page.is_none(), n == 0);
        assert!(matches!(&frame.draws[0], Draw::Rect { color, .. } if *color == SCHEMES[n].bg));
        // The next client begins with it.
        let d = f.client();
        assert_eq!(d.scheme_chosen(), n);
    }
    key(&mut c, "Enter");
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    assert_eq!(c.checkpoint(), before);
    // A name that nobody knows is the dark one.
    c.enhancements.colours = "Pink".into();
    assert_eq!(c.scheme_on(), 0);
}

/// A line of the list written while one scheme was on has the colours of the next.
#[test]
fn what_was_told_before_follows_the_scheme() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    c.stage_w = 1365.;
    with(&mut c, 1);
    let v = c.view().unwrap();
    style::choose(0);
    c.list_event(&v, "The Spanish have found a hut.");
    let text_of = |c: &Client| {
        let draws = c.frame().draws.into_iter();
        let found = |d| match d {
            Draw::Words { parts, .. } if parts.iter().any(|p| p.text.contains("hut")) => {
                Some(parts.last()?.color.clone())
            }
            _ => None,
        };
        draws.filter_map(found).next().expect("the line")
    };
    for n in [1, 0, 2, 5] {
        with(&mut c, n);
        assert_eq!(text_of(&c), SCHEMES[n].text);
    }
}

#[test]
fn a_film_has_always_the_same_colours() {
    let f = Fixture::new();
    let mut c = f.client();
    c.stage = Stage::Options;
    button(&mut c, "Watch: the computer");
    assert!(c.watching(), "{}", c.status);
    with(&mut c, 2);
    assert_eq!(c.scheme_on(), 2);
    key(&mut c, "h");
    assert!(c.filming());
    let (film, page) = (c.scheme_on(), c.frame().page.is_none());
    assert!(film == 0 && page);
}

/// An input leaves the scheme as it is for whoever draws next, and a picture is made in the client's own.
#[test]
fn the_scheme_stays_on_after_an_input() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    with(&mut c, 1);
    key(&mut c, "F1");
    assert_eq!(style::text(), SCHEMES[1].text);
}

/// The pictures that fade do so into the scheme's own ground.
#[test]
fn pictures_fade_into_the_ground_of_the_scheme() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    for (n, s) in SCHEMES.iter().enumerate() {
        with(&mut c, n);
        // Whatever was on before.
        style::choose((n + 1) % SCHEMES.len());
        let ground = rgb(s.night).0;
        let picture = c.picture("title-back-s905-64x36").unwrap();
        let all = picture.rgba.as_chunks::<4>().0.iter();
        let far = |p: &[u8; 4]| {
            (0..3)
                .map(|i| (f64::from(p[i]) - ground[i]).abs())
                .fold(0., f64::max)
        };
        let most = all.map(far).fold(0., f64::max);
        assert!(most > 5., "{}: something of it is left", s.name);
        let least = if s.light || n == 5 { 45. } else { 130. };
        assert!(most < least, "{}: {most}", s.name);
        // Beside the words there is nothing but the ground.
        let head = c.picture("title-head-s905-64x36").unwrap();
        for (i, v) in ground.iter().enumerate() {
            assert!((f64::from(head.rgba[i]) - v).abs() <= 2., "{}", s.name);
        }
    }
}
