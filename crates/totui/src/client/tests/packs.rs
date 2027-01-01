//! New games with a modpack, from its card to the saved game. The modpacks are made here.
use super::maps::{has, quiet};
use super::*;
use crate::client::packs::ShelfAct;

const RULES: &str = include_str!("../../../../engine/tests/fixtures/campaign-rules.txt");

fn mods(f: &Fixture) -> PathBuf {
    f.rules_root().join("Mods")
}

fn put(f: &Fixture, name: &str, bytes: &[u8]) {
    let path = mods(f).join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

/// The Rules of the fixture with a unit of another name.
fn own_rules(name: &str) -> String {
    let settings = include_str!("../../../../engine/tests/fixtures/builtin-settings.txt");
    let leader = |n: usize| {
        let colour = n % 7 + 1;
        format!(
            "He{n}, She{n}, 0, {colour}, {}, People{n}, Folk{n}, 1, 1, 1\n",
            n % 4
        )
    };
    let leaders: String = (0..21).map(leader).collect();
    let rules = format!("{RULES}\n{settings}\n@LEADERS\n{leaders}");
    let at = rules.find("@UNITS").unwrap();
    let row = at + rules[at..].find('\n').unwrap() + 1;
    let end = row + rules[row..].find(',').unwrap();
    format!("{}{name}{}", &rules[..row], &rules[end..])
}

fn sheet(f: &Fixture, name: &str, colour: [u8; 3]) {
    let [r, g, b] = colour;
    let img = image::RgbaImage::from_fn(640, 640, |x, y| {
        image::Rgba([r ^ (x % 8) as u8, g ^ (y % 8) as u8, b, 255])
    });
    let path = mods(f).join(name);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    img.save(path).unwrap();
}

fn number(c: &Client, title: &str) -> usize {
    let packs = &c.wizard.as_ref().unwrap().found.packs;
    packs.iter().position(|p| p.title == title).unwrap()
}

fn choose(c: &mut Client, title: &str) {
    let n = number(c, title);
    c.action(Action::Modpacks(ShelfAct::Choose(n))).unwrap();
}

fn save(c: &mut Client, name: &str) {
    key(c, "Ctrl+s");
    edit(c, name);
    key(c, "Enter");
}

/// Without a modpack the page is as it was, with a way to add one; the page of them says where to put it.
#[test]
fn the_page_says_where_a_modpack_goes() {
    let f = Fixture::new();
    let mut c = f.client();
    c.action(Action::NewGameBoxes).unwrap();
    button(&mut c, "Add a modpack");
    assert!(c.shelf_open());
    assert!(has(&c, "There are none yet."));
    assert!(mods(&f).is_dir());
    assert!(has(&c, "To add one, put its folder or its ZIP file into"));
    // A system without such a window is told of, and the folder named.
    button(&mut c, "Open the folder");
    assert!(has(&c, "The folder cannot be shown: "));
    put(&f, "mine/Rules.txt", own_rules("Wanderer").as_bytes());
    button(&mut c, "Look again");
    assert!(has(&c, "Mine") && has(&c, "Changes the rules."));
    key(&mut c, "Escape");
    assert!(c.new_page_open());
    // Now there is a row of them on the page itself.
    assert!(has(&c, "Modpacks") && has(&c, "All 1, or add one"));
    key(&mut c, "Escape");
    assert!(c.wizard.is_none());
}

#[test]
fn a_game_with_a_modpack_is_begun_saved_and_goes_on() {
    let f = Fixture::new();
    put(&f, "mine/Rules.txt", own_rules("Wanderer").as_bytes());
    sheet(&f, "mine/units.bmp", [200, 10, 90]);
    let mut c = f.client();
    c.action(Action::NewGameBoxes).unwrap();
    choose(&mut c, "Mine");
    assert!(c.new_page_open(), "{:?}", c.wizard.as_ref().unwrap().found);
    assert!(has(&c, "All else is as in this kind of game."));
    // Chosen once more it is not chosen any more.
    choose(&mut c, "Mine");
    assert!(c.wizard.as_ref().unwrap().pack.is_none());
    choose(&mut c, "Mine");
    c.action(Action::Accept).unwrap();
    assert!(c.loaded.is_some(), "{}", c.status);
    quiet(&mut c);
    let names = c.loaded.as_ref().unwrap().resources.rules.unit_names();
    assert_eq!(names[0], "Wanderer");
    let board = c.checkpoint().unwrap();
    assert!(board.contains(" pack="), "{}", &board[..300]);
    save(&mut c, "mine");

    // In a client without a game, and in one that plays another.
    for other in [false, true] {
        let mut c = f.client();
        if other {
            c.action(Action::NewGameBoxes).unwrap();
            choose(&mut c, "Mine");
            c.action(Action::Accept).unwrap();
        }
        c.load_game("mine").unwrap();
        assert_eq!(c.checkpoint().unwrap(), board);
        let names = c.loaded.as_ref().unwrap().resources.rules.unit_names();
        assert_eq!(names[0], "Wanderer");
    }

    // The folder may have another name now, and the pictures others: the rules are the same.
    fs::rename(mods(&f).join("mine"), mods(&f).join("yours")).unwrap();
    sheet(&f, "yours/units.bmp", [1, 2, 3]);
    let mut c = f.client();
    c.load_game("mine").unwrap();
    assert_eq!(c.checkpoint().unwrap(), board);

    // With other rules, or without them, it says so and nothing is loaded.
    fs::rename(mods(&f).join("yours"), mods(&f).join("mine")).unwrap();
    put(&f, "mine/Rules.txt", own_rules("Stranger").as_bytes());
    let mut c = f.client();
    let why = c.load_game("mine").unwrap_err();
    assert!(
        why.starts_with("This game was begun with another edition of the modpack Mine"),
        "{why}"
    );
    fs::remove_dir_all(mods(&f).join("mine")).unwrap();
    let why = c.load_game("mine").unwrap_err();
    assert!(
        why.starts_with(
            "This game is played with the modpack Mine, which is not here. Put its folder into"
        ),
        "{why}"
    );
    assert!(c.loaded.is_none());
}

/// The usual opponents cannot play by every modpack's rules: then ToTEngine's own take their place, and the setting says so.
#[test]
fn the_originals_ai_gives_way_where_it_cannot_play() {
    let f = Fixture::new();
    let fast = own_rules("Wanderer").replacen("\n3", "\n5", 1);
    put(&f, "fast/Rules.txt", fast.as_bytes());
    let mut c = f.client();
    c.action(Action::NewGameBoxes).unwrap();
    c.wizard.as_mut().unwrap().chosen.policy = AiPolicy::OriginalUnits1;
    let said = |c: &Client| texts_of(c).join(" ");
    assert!(said(&c).contains("the original's AI"), "{}", said(&c));
    choose(&mut c, "Fast");
    assert!(said(&c).contains("ToTEngine's own AI"), "{}", said(&c));
    c.action(Action::Setting(setup::Setting::Opponents))
        .unwrap();
    assert!(has(
        &c,
        "The original's AI cannot play by this modpack's rules"
    ));
    key(&mut c, "Escape");
    c.action(Action::Accept).unwrap();
    let played = c.loaded.as_ref().unwrap().session.policy();
    assert_eq!(played, AiPolicy::BuiltIn1);
    assert!(
        c.status.contains("Opponents: ToTEngine's own AI."),
        "{}",
        c.status
    );
}

/// Pictures decide nothing: a game goes on without them.
#[test]
fn a_game_with_other_pictures_goes_on_without_them() {
    let f = Fixture::new();
    sheet(&f, "paint/cities.bmp", [200, 10, 90]);
    let mut c = f.client();
    c.action(Action::NewGameBoxes).unwrap();
    let plain = c.wizard.as_ref().unwrap().pack;
    assert!(plain.is_none());
    choose(&mut c, "Paint");
    c.action(Action::Accept).unwrap();
    quiet(&mut c);
    let loaded = c.loaded.as_ref().unwrap();
    assert_eq!(loaded.resources.sheets["cities"].get_pixel(0, 0)[0], 200);
    assert!(!loaded.session.pack().unwrap().rules());
    let board = c.checkpoint().unwrap();
    save(&mut c, "painted");
    fs::remove_dir_all(mods(&f)).unwrap();
    let mut c = f.client();
    c.load_game("painted").unwrap();
    assert_eq!(c.checkpoint().unwrap(), board);
    assert!(
        c.status.contains("The modpack Paint is not here"),
        "{}",
        c.status
    );
}

/// What is wrong with a modpack stands on its card, and the game before is still there to begin.
#[test]
fn a_broken_modpack_says_why_and_begins_nothing() {
    let f = Fixture::new();
    // An older edition's would be completed; these say that they are of today.
    put(
        &f,
        "few/Rules.txt",
        b"@COSMIC\n3\n@UNITS_ADVANCED\n11111111\n",
    );
    put(&f, "large/Rules.txt", b"@COSMIC\n333333\n");
    put(&f, "picture/units.bmp", b"BM is no picture");
    let mut small = Vec::new();
    image::RgbaImage::new(3, 3)
        .write_to(
            &mut std::io::Cursor::new(&mut small),
            image::ImageFormat::Bmp,
        )
        .unwrap();
    put(&f, "small/units.bmp", &small);
    put(
        &f,
        "worlds/Rules.txt",
        format!(
            "{}\n@SECONDARY_MAPS\n3\n4,1,1\n4,1,1\n4,1,1\n",
            own_rules("W")
        )
        .as_bytes(),
    );
    let mut c = f.client();
    c.action(Action::NewGameBoxes).unwrap();
    assert!(c.wizard.as_ref().unwrap().found.packs[number(&c, "Large")]
        .fault
        .is_some());
    for (title, why) in [
        ("Large", "Its Rules.txt cannot be read: line 2, "),
        ("Few", "Its rules cannot be played: its table @"),
        ("Picture", "Its units.bmp cannot be read: "),
        ("Small", "Its pictures do not fit this game: "),
    ] {
        choose(&mut c, title);
        assert!(c.shelf_open());
        let fault = c.wizard.as_ref().unwrap().found.packs[number(&c, title)]
            .fault
            .clone();
        assert!(
            fault.clone().is_some_and(|f| f.starts_with(why)),
            "{title}: {fault:?}"
        );
        assert!(c.wizard.as_ref().unwrap().pack.is_none());
    }
    // This installation has the Original game alone.
    let n = number(&c, "Worlds");
    assert!(c.action(Action::Modpacks(ShelfAct::Choose(n))).is_err());
    for width in [1024., 1366., 1700.] {
        c.stage_w = width;
        assert_no_overlaps(&c, "modpacks");
    }
    key(&mut c, "Escape");
    c.action(Action::Accept).unwrap();
    assert!(c.loaded.is_some());
    assert!(!c.checkpoint().unwrap().contains(" pack="));
}

/// A ReadMe has pages, and Esc leads back a step at a time.
#[test]
fn a_readme_is_read_page_by_page() {
    let f = Fixture::new();
    let text: String = (1..=80)
        .map(|n| format!("Word number {n}.\r\n\r\n"))
        .collect();
    put(&f, "mine/readme.txt", text.as_bytes());
    put(&f, "mine/Rules.txt", own_rules("Wanderer").as_bytes());
    for n in 0..11 {
        put(
            &f,
            &format!("more{n:02}/Rules.txt"),
            own_rules("Wanderer").as_bytes(),
        );
    }
    let mut c = f.client();
    c.action(Action::NewGameBoxes).unwrap();
    button(&mut c, "All 12, or add one");
    assert!(has(&c, "Page 1 of 2"));
    key(&mut c, "PageDown");
    key(&mut c, "PageDown");
    assert!(has(&c, "Page 2 of 2") && has(&c, "More10"));
    key(&mut c, "PageUp");
    assert_no_overlaps(&c, "modpacks with a ReadMe");
    button(&mut c, "ReadMe");
    assert!(!has(&c, "Modpacks"));
    assert!(has(&c, "Word number 1.") && !has(&c, "Word number 80."));
    for _ in 0..9 {
        key(&mut c, "PageDown");
    }
    assert!(has(&c, "Word number 80.") && !has(&c, "Word number 1."));
    key(&mut c, "Escape");
    assert!(c.shelf_open() && has(&c, "More00"));
    key(&mut c, "Escape");
    assert!(c.new_page_open());
}

/// A scenario with somebody else's pictures is the same game: rules, board and saved game do not know of them.
#[test]
fn a_scenario_is_shown_with_the_pictures_chosen_for_it() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    let path = "Scenario/Hannibal/Hannibal.scn";
    let scratch = tempfile::tempdir().unwrap();
    let mods = scratch.path().join("Mods");
    let sheet = |name: &str, size: u32| {
        let img = image::RgbaImage::from_fn(size, size, |x, y| {
            image::Rgba([201, (x % 8) as u8, (y % 8) as u8, 255])
        });
        let path = mods.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        img.save(path).unwrap();
    };
    sheet("aaa/units.bmp", 700);
    sheet("mine/units.bmp", 700);
    sheet("kings/units.bmp", 700);
    let kings = "Pictures for the scenario of the four kings\n";
    fs::write(mods.join("kings/readme.txt"), kings).unwrap();
    fs::write(
        mods.join("mine/readme.txt"),
        "New figures for the Hannibal scenario\n",
    )
    .unwrap();
    // Rules beside the pictures are not looked at.
    fs::write(mods.join("mine/Rules.txt"), own_rules("Wanderer")).unwrap();
    let client = || seeded_client(home.to_str().unwrap().into(), scratch.path().join("saves"));
    let begin = |c: &mut Client| {
        let Some(Modal::ScenarioStart(choice)) = c.modal.take() else {
            panic!("no page: {}", c.status);
        };
        c.start_scenario_with(&choice, Some(5)).unwrap();
        quiet(c);
    };
    let units =
        |c: &Client| c.loaded.as_ref().unwrap().resources.sheets["units"].get_pixel(1, 1)[0];

    let mut c = client();
    c.pick_scenario(path).unwrap();
    begin(&mut c);
    let (plain, rules) = (
        c.checkpoint().unwrap(),
        c.loaded.as_ref().unwrap().resources.identity(),
    );
    assert_ne!(units(&c), 201);

    let mut c = client();
    c.pick_scenario(path).unwrap();
    for width in [1024., 1366., 1700.] {
        c.stage_w = width;
        assert_no_overlaps(&c, "a scenario with pictures to choose");
        let inside = |b: &Button| b.x >= 0. && b.x + b.w <= width;
        assert!(c.buttons().iter().all(inside), "{width}");
        assert!(texts_of(&c).contains(&"The author's".to_string()));
    }
    c.action(Action::StartPage(brief::Page::Pictures(0)))
        .unwrap();
    assert_no_overlaps(&c, "pictures of a scenario");
    let labels: Vec<String> = c.buttons().into_iter().map(|b| b.label).collect();
    // Each of the three has its units beside it, and the author's row has none.
    let samples: Vec<String> = (c.frame().draws.into_iter())
        .filter_map(|d| match d {
            Draw::Sprite {
                sprite, w: 196., ..
            } => Some(sprite),
            _ => None,
        })
        .collect();
    assert_eq!(samples.len(), 3);
    for name in &samples {
        assert!(
            c.picture(name).is_some_and(|p| (p.w, p.h) == (196, 62)),
            "{name}"
        );
    }
    // The one that names this scenario comes first.
    for label in [
        "● As its author made them",
        "○ Mine, made for this scenario",
        "○ Aaa",
        "○ Kings",
    ] {
        assert!(labels.iter().any(|l| l == label), "{labels:?}");
    }
    button(&mut c, "Mine, made for this scenario");
    button(&mut c, "Done [Enter]");
    assert!(texts_of(&c).contains(&"Mine".to_string()));
    begin(&mut c);
    assert_eq!(units(&c), 201);
    assert_eq!(c.checkpoint().unwrap(), plain);
    assert_eq!(c.loaded.as_ref().unwrap().resources.identity(), rules);
    save(&mut c, "painted");

    // The choice is kept, for the page and for the saved game.
    let mut c = client();
    c.load_game("painted").unwrap();
    assert_eq!((units(&c), c.checkpoint().unwrap()), (201, plain.clone()));
    let mut c = client();
    c.pick_scenario(path).unwrap();
    assert!(texts_of(&c).contains(&"Mine".to_string()));

    // Pictures that do not fit, or are gone, leave the author's, and it is said.
    for broken in [true, false] {
        match broken {
            true => sheet("mine/units.bmp", 20),
            false => fs::remove_dir_all(&mods).unwrap(),
        }
        let mut c = client();
        c.load_game("painted").unwrap();
        assert_ne!(units(&c), 201);
        assert_eq!(c.checkpoint().unwrap(), plain);
        let said = |n: &(i16, String)| n.1.starts_with("The pictures of Mine are not shown: ");
        assert!(c.notice_log.iter().any(said), "{:?}", c.notice_log);
    }
}
