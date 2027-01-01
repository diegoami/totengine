//! The modpacks of a new game: a row of cards on its page ([`super::anew`]), and a page of their own with everything that there
//! is to say of each. What a modpack is and how it is read stands in [`crate::resources::packs`].

use super::anew::short;
use super::front::{frame, size_for, Look, Sheet, GAP, LINE, SMALL};
use super::gallery::{picture_name, EDGE};
use super::saves::fit;
use super::setup::{Step, Wizard};
use super::*;
use crate::resources::packs::{self, zip, Modpack};
use engine::tribes::Pack;

/// What is done on the page of the modpacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShelfAct {
    Open,
    Back,
    Turn(i32),
    /// The modpack of this number, or none any more if it was chosen already.
    Choose(usize),
    ReadMe(usize),
    Unpack(usize),
    /// Looks again at what there is.
    Look,
    /// Shows our own folder in the system's window of files.
    Folder,
}

/// How the page of the modpacks stands.
#[derive(Debug, Default)]
pub(super) struct Shelf {
    page: usize,
    /// The ReadMe that is read, and its page.
    reading: Option<(usize, usize)>,
    /// What came of the last thing that was done.
    said: Option<String>,
}

const TOP: f64 = 156.;
const ACROSS: usize = 3;
const DOWN: usize = 3;
const CARD_H: f64 = 172.;
const FOOT: f64 = 716.;
/// The lines of a ReadMe on one page, and how wide they are.
const LINES: usize = 27;
const READ_W: f64 = 820.;

/// The row on the page of a new game.
pub(super) const ROW_H: f64 = 62.;
pub(super) const ROW: usize = 4;

/// Shows a folder of ours in the system's own window. It is never one that a modpack names.
fn show_folder(folder: &Path) -> Result<(), String> {
    let program = match std::env::consts::OS {
        "windows" => "explorer.exe",
        "macos" => "open",
        _ => "xdg-open",
    };
    if cfg!(test) {
        return Err(format!("{program} is not there"));
    }
    let shown = std::process::Command::new(program).arg(folder).spawn();
    shown.map(|_| ()).map_err(|e| e.to_string())
}

/// The mark by which the adapters ask for the picture of a modpack.
fn pictured(pack: &Modpack) -> String {
    let mark = crate::resources::fingerprint(pack.name.as_bytes());
    format!("m{mark:x}")
}

/// Some of its units, if it has any.
pub(super) fn samples(pack: &Modpack, (x, y): (f64, f64), (w, h): (f64, f64)) -> Option<Draw> {
    pack.changes.contains(&"units").then(|| Draw::Sprite {
        x,
        y,
        w,
        h,
        sprite: picture_name("card", &pictured(pack), w, h),
    })
}

/// What a card says that a modpack changes.
fn changes(pack: &Modpack) -> String {
    match pack.changes.split_last() {
        None => "Nothing that is used here".into(),
        Some((last, [])) => format!("Changes the {last}"),
        Some((last, first)) => format!("Changes the {} and {last}", first.join(", ")),
    }
}

/// What the band of a new game with a modpack tells, a line each.
pub(super) fn told(pack: &Modpack) -> Vec<String> {
    let by = pack
        .by
        .iter()
        .map(|by| format!("By {by}, as its ReadMe has it."));
    let changes = format!("{}. All else is as in this kind of game.", changes(pack));
    let mut told: Vec<String> = by.chain([changes]).collect();
    if pack.scripted {
        told.push("Its story is missing here: scripts tell it, and they are not run.".into());
    }
    if !pack.unused.is_empty() {
        told.push(format!("Not used here: {}.", pack.unused.join(", ")));
    }
    told
}

/// The modpacks that the row on the page shows: the one that is chosen first.
pub(super) fn in_the_row(w: &Wizard) -> Vec<usize> {
    let chosen = w.pack.map(|p| p.0);
    let all = 0..w.found.packs.len();
    let good = all.filter(|&n| w.found.packs[n].fault.is_none() && Some(n) != chosen);
    chosen.into_iter().chain(good).take(ROW).collect()
}

impl Client {
    pub(super) fn shelf_open(&self) -> bool {
        matches!(self.modal, Some(Modal::Wizard))
            && (self.wizard.as_ref()).is_some_and(|w| w.step() == Step::Modpacks)
    }

    /// The files of this kind of game with those of a modpack.
    pub(super) fn load_modpack(
        &self,
        pack: &Modpack,
        kind: Kind,
    ) -> Result<(Resources, Atlas, Pack), String> {
        let home = Path::new(self.home.trim());
        let (resources, word) = Resources::load_pack(home, pack, kind)?;
        let atlas = Atlas::load(&resources)
            .map_err(|why| format!("Its pictures do not fit this game: {why}."))?;
        // The further worlds have pictures of their own.
        maps::others(&resources)
            .map_err(|why| format!("Its pictures do not fit this game: {why}."))?;
        Ok((resources, atlas, word))
    }

    /// The picture of the modpack with this mark.
    pub(super) fn modpack_picture(&self, mark: &str, w: u32, h: u32) -> Option<atlas::Sprite> {
        let there: &[Modpack] = match &self.modal {
            Some(Modal::ScenarioStart(choice)) => &choice.paints,
            _ => &self.wizard.as_ref()?.found.packs,
        };
        let pack = there.iter().find(|p| pictured(p) == mark)?;
        let picture = pack.picture(w, h, style::rgb(style::inset()))?;
        Some(atlas::Sprite {
            w: picture.width(),
            h: picture.height(),
            rgba: picture.into_raw(),
        })
    }

    /// The modpack of a saved game, in the files that are here now.
    pub(super) fn modpack_of_a_save(
        &self,
        word: Pack,
        kind: Kind,
    ) -> Result<Option<(Resources, Atlas)>, String> {
        let name = word.name.as_str();
        let found = packs::find(Path::new(self.home.trim()), &self.saves);
        let mut same_name = None;
        // By its name first; a folder that has another name now is known by its mark.
        let (named, others): (Vec<_>, Vec<_>) = found.packs.iter().partition(|p| p.name == name);
        for (pack, by_name) in named
            .iter()
            .map(|p| (p, true))
            .chain(others.iter().map(|p| (p, false)))
        {
            if !by_name && !word.rules() || !pack.kinds().contains(&kind) {
                continue;
            }
            match self.load_modpack(pack, kind) {
                Ok((resources, atlas, here)) if here.mark == word.mark => {
                    return Ok(Some((resources, atlas)));
                }
                Ok(_) if by_name => same_name = Some("with other rules than these".to_string()),
                Err(why) if by_name => same_name = Some(why),
                _ => {}
            }
        }
        if !word.rules() {
            // Only pictures are missing.
            return Ok(None);
        }
        let folder = packs::own_folder(&self.saves);
        Err(match same_name {
            Some(why) if why.starts_with("with") => format!(
                "This game was begun with another edition of the modpack {name}: its rules, events or city names differ, so it cannot go on."
            ),
            Some(why) => format!("This game is played with the modpack {name}. {why}"),
            None => format!(
                "This game is played with the modpack {name}, which is not here. Put its folder into {}.",
                folder.display()
            ),
        })
    }

    pub(super) fn modpacks(&mut self, act: ShelfAct) -> Result<(), String> {
        let folder = packs::own_folder(&self.saves);
        let w = self.wizard.as_deref_mut().ok_or("no new game")?;
        match act {
            ShelfAct::Open => {
                // Ours, so that there is a place to put them into.
                if let Err(why) = std::fs::create_dir_all(&folder) {
                    w.shelf.said = Some(format!("The folder cannot be made: {why}."));
                }
                w.show_the_modpacks();
            }
            ShelfAct::Back => {
                if w.shelf.reading.take().is_none() {
                    w.leave_the_modpacks();
                }
            }
            ShelfAct::Turn(by) => {
                let turned = |page: usize, pages: usize| {
                    page.saturating_add_signed(by as isize)
                        .min(pages.saturating_sub(1))
                };
                match &mut w.shelf.reading {
                    Some((n, page)) => {
                        let pages = w.found.packs.get(*n).map_or(1, |p| readme(p).len());
                        *page = turned(*page, pages);
                    }
                    None => {
                        let cards = w.found.packs.len() + w.found.archives.len();
                        w.shelf.page = turned(w.shelf.page, cards.div_ceil(ACROSS * DOWN));
                    }
                }
            }
            ShelfAct::Folder => {
                let opened = show_folder(&folder);
                w.shelf.said = opened.err().map(|why| {
                    format!(
                        "The folder cannot be shown: {why}. It is {}.",
                        folder.display()
                    )
                });
                // The focus stays: nothing on the page has changed.
                self.modal_id += 1;
                return Ok(());
            }
            ShelfAct::ReadMe(n) => w.shelf.reading = Some((n, 0)),
            ShelfAct::Look => {
                w.shelf.said = None;
                self.look_for_modpacks();
            }
            ShelfAct::Unpack(n) => {
                let Some(archive) = w.found.archives.get(n).cloned() else {
                    return Ok(());
                };
                let said = match zip::unpack(&archive.path, &folder) {
                    Ok(done) => {
                        let left = match done.programs.len() {
                            0 => String::new(),
                            1 => format!(
                                " {} was left out: programs are never used.",
                                done.programs[0]
                            ),
                            n => format!(" {n} programs were left out: they are never used."),
                        };
                        format!("{}: {} files unpacked.{left}", archive.name, done.files)
                    }
                    Err(why) => format!("{} cannot be unpacked: {why}.", archive.name),
                };
                self.look_for_modpacks();
                if let Some(w) = self.wizard.as_deref_mut() {
                    w.shelf.said = Some(said);
                }
            }
            ShelfAct::Choose(n) => {
                let chosen = w.pack.is_some_and(|p| p.0 == n);
                let kinds = w.found.packs.get(n).ok_or("no such modpack")?.kinds();
                let kind = match kinds.contains(&w.kind) {
                    true => w.kind,
                    false => {
                        let there = kinds.into_iter().find(|k| w.kinds.contains(k));
                        there.ok_or("This installation has no game of the kind that it is for.")?
                    }
                };
                let chosen = (!chosen).then_some(n);
                match self.choose_files(kind, chosen) {
                    Ok(()) => {
                        if let Some(w) = self.wizard.as_deref_mut() {
                            w.leave_the_modpacks();
                        }
                    }
                    Err(why) => {
                        let w = self.wizard.as_deref_mut().ok_or("no new game")?;
                        if let Some(pack) = w.found.packs.get_mut(n) {
                            pack.fault = Some(why);
                        }
                        w.show_the_modpacks();
                    }
                }
            }
        }
        self.focus_button = 0;
        self.modal_id += 1;
        Ok(())
    }

    /// The modpacks as they are now; the one that is chosen stays so.
    fn look_for_modpacks(&mut self) {
        let found = packs::find(Path::new(self.home.trim()), &self.saves);
        if let Some(w) = self.wizard.as_deref_mut() {
            let name = w.pack.map(|p| w.found.packs[p.0].name.clone());
            let at = name.and_then(|name| found.packs.iter().position(|p| p.name == name));
            w.pack = w.pack.and_then(|(_, word)| Some((at?, word)));
            w.found = found;
            w.shelf.page = 0;
        }
    }

    /// The page of the modpacks, on the stage as wide as it is.
    pub(super) fn shelf(&self, w: &Wizard) -> Sheet {
        let wide = self.stage_w;
        let mut s = Sheet {
            draws: vec![
                rect(0., 0., wide, 768., style::page()),
                rect(0., 0., wide, TOP - 20., style::night()),
                rect(0., TOP - 20., wide, 1., style::gold_dim()),
            ],
            buttons: Vec::new(),
            focus: self.focus_button,
        };
        if let Some((n, page)) = w.shelf.reading {
            if let Some(pack) = w.found.packs.get(n) {
                self.shelf_readme(pack, page, &mut s);
                return s;
            }
        }
        s.words(EDGE, 20., "Modpacks", style::TYPE_TITLE, style::gold());
        let room = wide - 2. * EDGE;
        let folder = packs::own_folder(&self.saves);
        let add = format!(
            "To add one, put its folder or its ZIP file into {}. A folder Mods in your Test of Time installation is looked at too; \
             nothing is ever written there.",
            folder.display()
        );
        let lines = brief::plain_wrap(&add, style::TYPE_SMALL, room / style::WIDEST);
        let lines: Vec<String> = lines.into_iter().take(2).collect();
        let end = s.lines((EDGE, 56.), &lines, style::TYPE_SMALL, style::text());
        if let Some(said) = &w.shelf.said {
            let said = fit(said, style::TYPE_SMALL, room);
            s.words(EDGE, end + 4., &said, style::TYPE_SMALL, style::gold());
        }
        let packs = w.found.packs.len();
        let cards = packs + w.found.archives.len();
        let on_page = ACROSS * DOWN;
        let step = ((room + GAP) / ACROSS as f64).floor();
        for (place, n) in (w.shelf.page * on_page..cards).take(on_page).enumerate() {
            let x = EDGE + (place % ACROSS) as f64 * step;
            let y = TOP + (place / ACROSS) as f64 * (CARD_H + GAP);
            let place = (x, y, step - GAP, CARD_H);
            match n.checked_sub(packs) {
                None => shelf_card(w, n, place, &mut s),
                Some(n) => archive_card(w, n, place, &mut s),
            }
        }
        if cards == 0 {
            let none = "There are none yet.";
            s.words(EDGE, TOP + 8., none, style::TYPE_BODY, style::text_bright());
        }
        let mut x = EDGE;
        let pages = cards.div_ceil(on_page);
        let turn = |by| Action::Modpacks(ShelfAct::Turn(by));
        let mut links = vec![
            ("Back [Esc]", Action::Modpacks(ShelfAct::Back)),
            ("Open the folder", Action::Modpacks(ShelfAct::Folder)),
            ("Look again", Action::Modpacks(ShelfAct::Look)),
        ];
        if w.shelf.page + 1 < pages {
            links.push(("Next page [PgDn]", turn(1)));
        }
        if w.shelf.page > 0 {
            links.push(("Page before [PgUp]", turn(-1)));
        }
        for (label, action) in links {
            x = s.link(x, FOOT, label, style::TYPE_BODY, action) + 26.;
        }
        if pages > 1 {
            let page = format!("Page {} of {pages}", w.shelf.page + 1);
            s.words(x, FOOT + 2., &page, style::TYPE_BODY, style::text_dim());
        }
        s
    }

    fn shelf_readme(&self, pack: &Modpack, page: usize, s: &mut Sheet) {
        s.words(EDGE, 20., &pack.title, style::TYPE_TITLE, style::gold());
        let names: Vec<&str> = pack.readme.iter().map(|r| r.name.as_str()).collect();
        let names = names.join(", ");
        s.words(EDGE, 60., &names, style::TYPE_BODY, style::text_dim());
        let pages = readme(pack);
        let none = Vec::new();
        let lines = pages.get(page).unwrap_or(&none);
        s.lines((EDGE, TOP), lines, style::TYPE_BODY, style::text());
        let turn = |by| Action::Modpacks(ShelfAct::Turn(by));
        let mut x = s.link(
            EDGE,
            FOOT,
            "Back [Esc]",
            style::TYPE_BODY,
            Action::Modpacks(ShelfAct::Back),
        ) + 26.;
        if page + 1 < pages.len() {
            x = s.link(x, FOOT, "Next page [PgDn]", style::TYPE_BODY, turn(1)) + 26.;
        }
        if page > 0 {
            x = s.link(x, FOOT, "Page before [PgUp]", style::TYPE_BODY, turn(-1)) + 26.;
        }
        let said = format!("Page {} of {}", page + 1, pages.len().max(1));
        s.words(x, FOOT + 2., &said, style::TYPE_BODY, style::text_dim());
    }

    /// The row of the modpacks on the page of a new game, with the way to all of them.
    pub(super) fn modpack_row(&self, w: &Wizard, y: f64, s: &mut Sheet) {
        s.words(EDGE, y, "Modpacks", style::TYPE_BODY, style::text_bright());
        let row = in_the_row(w);
        let many = w.found.packs.len() + w.found.archives.len();
        let step = ((self.stage_w - 2. * EDGE + GAP) / (ROW + 1) as f64).floor();
        let mut x = EDGE;
        let top = y + 26.;
        for &n in &row {
            let pack = &w.found.packs[n];
            let place = (x, top, step - GAP, ROW_H);
            let chosen = w.pack.is_some_and(|p| p.0 == n);
            let focused = s.button(place, &pack.title, Action::Modpacks(ShelfAct::Choose(n)));
            frame(&mut s.draws, place, focused, chosen);
            let room = step - GAP - 20.;
            let sizes = [style::TYPE_BODY, style::TYPE_SMALL];
            let size = size_for(&pack.title, &sizes, room);
            let color = if chosen {
                style::gold()
            } else {
                style::text_bright()
            };
            let name = fit(&pack.title, size, room);
            s.words(x + 10., top + 8., &name, size, color);
            let what = short(&pack.changes.join(", "));
            let what = fit(&what, style::TYPE_SMALL, room);
            s.words(
                x + 10.,
                top + 34.,
                &what,
                style::TYPE_SMALL,
                style::text_dim(),
            );
            x += step;
        }
        let label = format!("All {many}, or add one");
        s.link(
            x + 4.,
            top + 18.,
            &label,
            style::TYPE_BODY,
            Action::Modpacks(ShelfAct::Open),
        );
    }
}

/// The pages of a modpack's ReadMe.
fn readme(pack: &Modpack) -> Vec<Vec<String>> {
    let mut lines = Vec::new();
    for file in &pack.readme {
        let Some(text) = file.text() else {
            lines.push(format!("{} cannot be read here.", file.name));
            continue;
        };
        for paragraph in text {
            match paragraph.is_empty() {
                true => lines.push(String::new()),
                false => lines.extend(brief::plain_wrap(&paragraph, style::TYPE_BODY, READ_W)),
            }
        }
        lines.push(String::new());
    }
    lines.chunks(LINES).map(<[String]>::to_vec).collect()
}

fn shelf_card(w: &Wizard, n: usize, place: (f64, f64, f64, f64), s: &mut Sheet) {
    let pack = &w.found.packs[n];
    let (x, y, wide, _) = place;
    let chosen = w.pack.is_some_and(|p| p.0 == n);
    let good = pack.fault.is_none();
    // Below it is the link to the ReadMe.
    let foot = if pack.readme.is_empty() { 0. } else { 30. };
    let focused = if good {
        let place = (x, y, wide, CARD_H - foot);
        s.button(place, &pack.title, Action::Modpacks(ShelfAct::Choose(n)))
    } else {
        false
    };
    frame(&mut s.draws, place, focused, chosen);
    let room = wide - 24.;
    let picture = (wide / 2. - 12.).floor();
    let pictured_here = pack.changes.contains(&"units");
    if pictured_here {
        let at = (x + wide - picture - 2., y + 2.);
        s.draws.extend(samples(pack, at, (picture, 62.)));
    }
    let beside = if pictured_here { room - picture } else { room };
    let size = size_for(&pack.title, &[style::TYPE_BODY, style::TYPE_SMALL], beside);
    let color = match (chosen, good) {
        (true, _) => style::gold(),
        (_, true) => style::text_bright(),
        _ => style::text_dim(),
    };
    let name = fit(&pack.title, size, beside);
    s.words(x + 12., y + 10., &name, size, color);
    let small = style::TYPE_SMALL;
    if let Some(by) = &pack.by {
        let by = fit(&format!("by {by}"), small, beside);
        s.words(x + 12., y + 36., &by, small, style::text_dim());
    }
    let mut lines: Vec<(String, &str)> = Vec::new();
    let mut add = |words: &str, most: usize, color| {
        let all = brief::plain_wrap(words, small, room / style::WIDEST);
        let long = all.len();
        for (n, line) in all.into_iter().take(most).enumerate() {
            let cut = n + 1 == most && long > most;
            lines.push((if cut { format!("{line} …") } else { line }, color));
        }
    };
    match &pack.fault {
        Some(why) => add(why, 3, style::warn()),
        None => add(&format!("{}.", changes(pack)), 2, style::text()),
    }
    if good && pack.scripted {
        let story = "Its story is missing here: scripts tell it, and they are not run.";
        add(story, 1, style::warn());
    }
    if good && pack.for_a_scenario {
        let made = match pack.changes.contains(&"rules") {
            true => "Made for one scenario: its rules and units are that one's.",
            false => "Made for one scenario: its units are that one's.",
        };
        add(made, 1, style::text());
    }
    if good && pack.is_old() {
        let old = "Older rules, completed from Test of Time's own.";
        add(old, 1, style::text());
    }
    if !pack.unused.is_empty() {
        add(
            &format!("Not used here: {}.", pack.unused.join(", ")),
            2,
            style::text_dim(),
        );
    }
    if let Some(about) = &pack.about {
        add(&format!("“{about}”"), 2, style::text_dim());
    }
    let low = y + CARD_H - 26.;
    let fits = ((low - y - 70.) / SMALL).floor() as usize;
    for (n, (line, color)) in lines.into_iter().take(fits).enumerate() {
        s.words(x + 12., y + 70. + n as f64 * SMALL, &line, small, color);
    }
    if !pack.readme.is_empty() {
        let act = Action::Modpacks(ShelfAct::ReadMe(n));
        s.link(x + 12., low, "ReadMe", small, act);
    }
}

fn archive_card(w: &Wizard, n: usize, place: (f64, f64, f64, f64), s: &mut Sheet) {
    let archive = &w.found.archives[n];
    let (x, y, wide, h) = place;
    frame(&mut s.draws, place, false, false);
    let room = wide - 24.;
    let name = fit(&archive.name, style::TYPE_BODY, room);
    s.words(
        x + 12.,
        y + 10.,
        &name,
        style::TYPE_BODY,
        style::text_bright(),
    );
    let words = match archive.zip {
        true => "An archive. It is unpacked into a folder beside it, without the programs in it.",
        false => "An archive of a kind that is not unpacked here. Unpack it into a folder beside it, then look again.",
    };
    let lines = brief::plain_wrap(words, style::TYPE_SMALL, room / style::WIDEST);
    s.lines((x + 12., y + 40.), &lines, style::TYPE_SMALL, style::text());
    if archive.zip {
        let key = (x + 12., y + h - LINE - 22., 150., 34.);
        let act = Action::Modpacks(ShelfAct::Unpack(n));
        s.key(key, "Unpack it", act, Look::Quiet);
    }
}
