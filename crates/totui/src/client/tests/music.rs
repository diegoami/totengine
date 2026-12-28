//! Which piece of music plays (#322). The files here are no music: the client hands them on without a look.
use super::*;
use crate::sounds::{Place, SoundFiles};
use engine::events::Music;
use engine::scripts::ScriptFiles;
use std::sync::Arc;

fn pieces(f: &Fixture, c: &mut Client, names: &[&str]) {
    let root = f.0.join("played");
    fs::create_dir_all(root.join("Music")).unwrap();
    for name in names {
        fs::write(root.join(format!("Music/{name}.mp3")), name).unwrap();
    }
    let root = root.canonicalize().unwrap();
    let mut files = SoundFiles::music();
    files.add(Place::Installation, &root, &root);
    c.loaded.as_mut().unwrap().resources.music = files;
    c.musician = Default::default();
}

fn now(c: &Client) -> Option<(u64, String)> {
    c.frame().music.map(|p| (p.serial, p.name))
}

fn over(c: &mut Client, serial: u64, failed: bool) {
    let id = 1 + c.receipts.keys().max().copied().unwrap_or(0);
    // Whatever the page has seen of the game since.
    c.input(0, id, Input::MusicOver { serial, failed }).unwrap();
}

#[test]
fn one_piece_follows_the_other_and_never_itself() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    assert_eq!((now(&c), c.frame().music_volume), (None, 4), "no files");
    pieces(
        &f,
        &mut c,
        &[
            "Alien",
            "Tolkien",
            "The Dome",
            "Ode to Joy",
            "Something else",
        ],
    );
    let before = c.checkpoint().unwrap();
    c.sync_music(false);
    let mut seen = std::collections::BTreeSet::new();
    let (mut serial, mut name) = now(&c).unwrap();
    for _ in 0..40 {
        seen.insert(name.clone());
        // It goes on while the game does.
        key(&mut c, "c");
        assert_eq!(now(&c), Some((serial, name.clone())));
        // Told twice, as by two pages: one piece is over, not two.
        over(&mut c, serial, false);
        let next = now(&c).unwrap();
        over(&mut c, serial, false);
        assert_eq!(now(&c).unwrap(), next);
        assert!(next.0 > serial && next.1 != name, "{next:?} after {name}");
        (serial, name) = next;
    }
    // The background's tracks alone: neither the king's nor a file that is none of them.
    let lot: Vec<_> = seen.iter().map(String::as_str).collect();
    assert_eq!(lot, ["alien.mp3", "the dome.mp3", "tolkien.mp3"]);
    assert_eq!(c.checkpoint().unwrap(), before, "for the ear alone");
    // Only the piece that plays is given out.
    assert_eq!(
        c.music(&name).unwrap(),
        fs::read(f.0.join("played/Music").join(match name.as_str() {
            "alien.mp3" => "Alien.mp3",
            "tolkien.mp3" => "Tolkien.mp3",
            _ => "The Dome.mp3",
        }))
        .unwrap()
    );
    assert_eq!(c.music("ode to joy.mp3"), None);
}

#[test]
fn a_wish_cuts_in_and_a_file_that_fails_is_not_tried_again() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    pieces(&f, &mut c, &["Alien", "Funeral March", "My Song"]);
    c.sync_music(false);
    let first = now(&c).unwrap();
    assert_eq!(first.1, "alien.mp3");
    assert!(c.play(&Music::File("music\\my song.mp3".into())));
    assert_eq!(now(&c).unwrap().1, "my song.mp3");
    assert!(c.play(&Music::Track(2)));
    let march = now(&c).unwrap();
    assert_eq!(march.1, "funeral march.mp3");
    // What is not there cuts nothing off.
    for wish in [
        Music::Track(6),
        Music::Track(1),
        Music::Track(99),
        Music::File("gone.mp3".into()),
    ] {
        assert!(!c.play(&wish), "{wish:?}");
        assert_eq!(now(&c).as_ref(), Some(&march));
    }
    // The only one of the background comes again, until it fails; then there is rest, and no asking again and again.
    over(&mut c, march.0, false);
    let alien = now(&c).unwrap();
    assert_eq!(alien.1, "alien.mp3");
    over(&mut c, alien.0, true);
    assert_eq!(now(&c), None);
    key(&mut c, "c");
    assert_eq!(now(&c), None);
    assert!(c.play(&Music::Track(2)), "a wish ends the rest");
    // Off and on.
    key(&mut c, "Shift+m");
    assert_eq!(
        (now(&c), c.frame().music_volume, c.status.as_str()),
        (None, 0, "Music off.")
    );
    assert!(!c.play(&Music::Track(2)));
    let d = f.client();
    assert!(!d.options.music && d.options.sound, "kept");
    key(&mut c, "Shift+m");
    assert_eq!(c.frame().music_volume, 4);
}

fn scripts(text: &str) -> Arc<ScriptFiles> {
    let mut files = ScriptFiles::default();
    files.insert("events.lua", text.as_bytes().to_vec());
    Arc::new(files)
}

/// A scenario whose scripts choose: they are asked each time, and may do what they like to the board they see. The game goes on
/// as one that was never asked.
#[test]
fn scripts_choose_the_music_and_cannot_reach_the_game() {
    let f = Fixture::new();
    let play = |music: bool| {
        let mut c = f.client();
        c.options.music = music;
        start(&mut c);
        pieces(&f, &mut c, &["One", "Two"]);
        c.loaded.as_mut().unwrap().resources.music_scripts = Some(scripts(
            "local n = 0
            civ.scen.onSelectMusic(function (track)
                n = n + 1
                for u in civ.iterateUnits() do civ.deleteUnit(u) end
                for i = 1, 100 do math.random() end
                civ.playMusic(n % 2 == 1 and 'One.mp3' or 'Two.mp3')
                return track
            end)",
        ));
        let mut heard = Vec::new();
        for _ in 0..3 {
            c.sync_music(false);
            if let Some((serial, name)) = now(&c) {
                heard.push(name);
                over(&mut c, serial, false);
            }
            c.order(Command::EndTurn).unwrap();
            ready(&mut c);
            if c.view().unwrap().decision.is_some() {
                research(&mut c);
            }
        }
        (c.checkpoint().unwrap(), heard)
    };
    let (with, heard) = play(true);
    let (without, silence) = play(false);
    // It keeps its own count from piece to piece.
    assert_eq!(heard, ["one.mp3", "two.mp3", "one.mp3"]);
    assert_eq!(silence, Vec::<String>::new());
    assert_eq!(with, without, "the same game to the last word");
}

/// Warring States' own scripts and files, if they are installed.
#[test]
fn installed_scripts_choose_a_piece_of_their_own() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
        return;
    };
    let path = "Scenario/china/Warring States.scn";
    if !home.join(path).is_file() {
        return;
    }
    let f = Fixture::new();
    let mut c = Client::new(home.display().to_string(), f.0.join("music-saves"));
    c.pick_scenario(path).unwrap();
    let Some(Modal::ScenarioStart(choice)) = c.modal.clone() else {
        panic!("preflight: {}", c.status);
    };
    c.start_scenario(&choice).unwrap();
    let before = c.checkpoint().unwrap();
    for _ in 0..3 {
        c.sync_music(false);
        let (serial, name) = now(&c).unwrap();
        assert!(name.ends_with(".mp3"), "{name}");
        assert!(c.music(&name).unwrap().len() > 100_000);
        over(&mut c, serial, false);
        assert_ne!(now(&c).unwrap().1, name);
    }
    assert_eq!(c.checkpoint().unwrap(), before);
}

/// Scripts that want a file that is not there are not asked again at each key: there is rest until something is asked for.
#[test]
fn scripts_that_choose_nothing_are_left_in_peace() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    pieces(&f, &mut c, &["One"]);
    c.loaded.as_mut().unwrap().resources.music_scripts = Some(scripts(
        "local n = 0
        civ.scen.onSelectMusic(function (track)
            n = n + 1
            civ.playMusic(n == 1 and 'Gone.mp3' or 'One.mp3')
        end)",
    ));
    for _ in 0..3 {
        key(&mut c, "c");
        assert_eq!(now(&c), None);
    }
    // Switched off and on, they are asked anew.
    key(&mut c, "Shift+m");
    key(&mut c, "Shift+m");
    assert_eq!(now(&c).unwrap().1, "one.mp3");
}

/// The menu plays what is picked, and has only what is there.
#[test]
fn a_track_is_picked_from_the_list() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let none = c.action(Action::PickMusic(None));
    assert!(none.unwrap_err().contains("disc's tracks"));
    pieces(&f, &mut c, &["Alien", "Ode to Joy", "The Dome"]);
    let before = c.checkpoint().unwrap();
    c.modal = None;
    c.action(Action::PickMusic(None)).unwrap();
    assert_no_overlaps(&c, "pick music");
    let labels: Vec<_> = c.buttons().into_iter().map(|b| b.label).collect();
    assert_eq!(labels[..3], ["Ode to Joy", "Alien", "The Dome"]);
    button(&mut c, "The Dome");
    assert_eq!(now(&c).unwrap().1, "the dome.mp3");
    assert!(c.modal.is_none());
    // By key too: the frame is on the first.
    c.action(Action::PickMusic(None)).unwrap();
    key(&mut c, "Enter");
    assert_eq!(now(&c).unwrap().1, "ode to joy.mp3");
    assert!(c.action(Action::PickMusic(Some(4))).is_err());
    c.options.music = false;
    assert!(c.action(Action::PickMusic(None)).is_err());
    assert_eq!(c.checkpoint().unwrap(), before);
}

/// The last screen has the hall of fame's piece, which does not begin again when it plays.
#[test]
fn the_end_has_its_music() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    pieces(&f, &mut c, &["Alien", "Ode to Joy"]);
    c.sync_music(false);
    assert_eq!(now(&c).unwrap().1, "alien.mp3");
    c.play_the_end();
    let joy = now(&c).unwrap();
    assert_eq!(joy.1, "ode to joy.mp3");
    c.play_the_end();
    assert_eq!(now(&c).unwrap(), joy);
}
