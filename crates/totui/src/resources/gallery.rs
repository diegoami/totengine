//! What the start screen shows of an installation: its scenarios, each once and by its own name, and pictures of them.
//! The files belong to the installation: they are read with bounds, and one that cannot be read has a card all the same.
use super::ship_picture::gifs;
use super::{
    child, client_rules_path, contained, dates, decode, fingerprint, intro, list_files, read,
    readme,
};
use crate::programs::Which;
use image::{imageops, Rgba, RgbaImage};
use std::path::Path;

/// So many scenario files are looked at.
const MOST_FILES: usize = 2000;

/// A file that a scenario can begin from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Start {
    pub path: String,
    /// What it is, whatever its folder is called ([`super::edition::known_by`]).
    pub known_by: Option<u64>,
    /// The side that its author chose in it.
    pub side: String,
    /// What its folder is called, where the card stands for several versions of a scenario.
    pub version: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Scenario {
    /// Its own name.
    pub title: String,
    /// Its first date, and from that to its last, with their era ([`dates`]).
    pub dates: Option<(String, String)>,
    /// Its first date's place in time, unless its calendar is none of this world.
    pub when: Option<i64>,
    pub sides: Vec<String>,
    /// Their numbers, in the same order, and that of the side whose objectives decide for all.
    pub civs: Vec<u8>,
    pub decides: Option<u8>,
    /// The side that a person is meant to play, by its author's words or the file.
    pub meant: Option<u8>,
    /// Its own file first.
    pub starts: Vec<Start>,
    /// The name of its picture; without one `None`.
    pub picture: Option<u64>,
    /// The file beside which that lies.
    pub picture_of: String,
    /// So many scenarios of one name and one first year are on this card; 0 where it is one.
    pub versions: usize,
    /// Where another scenario has the same name: what its folder has that the other's has not.
    pub folder: Option<String>,
    /// What a search looks through, [`folded`].
    words: String,
}

impl Start {
    /// As the tables of the programs and of the standard AI's games know it.
    pub fn which(&self) -> Which<'_> {
        Which::of(&self.path, self.known_by)
    }
}

impl Scenario {
    pub fn path(&self) -> &str {
        self.starts.first().map_or("", |s| s.path.as_str())
    }

    /// Whether every word that is searched for is in its name, its folder or its sides.
    pub fn answers(&self, search: &str) -> bool {
        folded(search)
            .split_whitespace()
            .all(|w| self.words.contains(w))
    }

    /// Its dates and sides, the longest line first.
    pub fn lines(&self) -> Vec<String> {
        let sides = match self.sides.len() {
            0 => String::new(),
            1 => "1 side".into(),
            n => format!("{n} sides"),
        };
        let sides = match self.versions {
            0 => sides,
            n => format!("{n} versions"),
        };
        let mut out = Vec::new();
        if let Some((from, span)) = &self.dates {
            out.extend([format!("{span} · {sides}"), span.clone()]);
            out.push(format!("{from} · {sides}"));
        }
        out.push(sides);
        if let Some(folder) = &self.folder {
            out.insert(0, format!("in {folder}"));
        }
        out
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Catalogue {
    /// The folder has the game in it.
    pub installed: bool,
    /// By their names.
    pub scenarios: Vec<Scenario>,
}

impl Catalogue {
    /// The scenario that has `path` among its starts.
    pub fn of(&self, path: &str) -> Option<usize> {
        let has = |s: &Scenario| s.starts.iter().any(|t| t.path.eq_ignore_ascii_case(path));
        self.scenarios.iter().position(has)
    }

    pub fn pictured(&self, mark: u64) -> Option<&Scenario> {
        self.scenarios.iter().find(|s| s.picture == Some(mark))
    }
}

/// Small letters without accents.
pub fn folded(words: &str) -> String {
    let plain = |c: char| match c {
        'à'..='å' => 'a',
        'ç' => 'c',
        'è'..='ë' => 'e',
        'ì'..='ï' => 'i',
        'ñ' => 'n',
        'ò'..='ö' => 'o',
        'ù'..='ü' => 'u',
        'ý' | 'ÿ' => 'y',
        c => c,
    };
    words.to_lowercase().chars().map(plain).collect()
}

/// One file as it was read.
struct Found {
    path: String,
    name: Option<String>,
    mark: u64,
    known_by: Option<u64>,
    dates: Option<(String, String)>,
    when: Option<i64>,
    sides: Vec<String>,
    civs: Vec<u8>,
    decides: Option<u8>,
    meant: Option<u8>,
    side: String,
}

fn folder_of(path: &str) -> &str {
    path.rsplit_once('/').map_or("", |(folder, _)| folder)
}

fn stem_of(path: &str) -> &str {
    let file = path.rsplit('/').next().unwrap_or(path);
    file.rsplit_once('.').map_or(file, |(stem, _)| stem)
}

fn labels_in(home: &Path, folder: &Path) -> Option<tot_kit::Labels> {
    let root = home.canonicalize().ok()?;
    let file = child(folder, "Labels.txt").ok()??;
    let bytes = read(&contained(&root, file).ok()?).ok()?;
    tot_kit::Labels::parse(&tot_kit::latin1(&bytes))
}

fn look(home: &Path, path: String, labels: Option<&tot_kit::Labels>) -> Found {
    let mut found = Found {
        name: None,
        mark: fingerprint(path.as_bytes()),
        known_by: None,
        dates: None,
        when: None,
        sides: Vec::new(),
        civs: Vec::new(),
        decides: None,
        meant: None,
        side: String::new(),
        path,
    };
    let Ok(bytes) = read(&home.join(&found.path)) else {
        return found;
    };
    found.mark = fingerprint(&bytes);
    found.known_by = super::edition::known_by(&bytes);
    let Ok(sav) = tot_kit::parse_sav(&bytes) else {
        return found;
    };
    // On all its maps, as it is played.
    let world = match engine::scenario::has_all_maps(&sav) {
        true => engine::several_maps::boot_all_maps(&sav, 0),
        false => engine::boot(&sav, 0),
    };
    // Midgard has months of its own.
    let own = home.join(folder_of(&found.path));
    let own = labels_in(home, &own);
    let installed = labels;
    let labels = own.as_ref().or(labels);
    let ends = world.briefing_end();
    let ends = ends.filter(|_| world.scenario_limit().is_some());
    if let Some(from) = world.date() {
        let span = dates::span(from, ends.unwrap_or(from), labels);
        found.dates = Some((dates::told(from, labels), span));
        found.when = dates::place(from, own.as_ref(), installed);
    }
    // The author's text has the dates as the original writes them.
    let text = |d: dates::Date| engine::calendar::date_text(d.0, d.1, labels);
    let spans = [world.date(), ends.or(world.date())].map(|d| d.map(text).unwrap_or_default());
    let side = |c: u8| {
        let civ = world.civs.get(usize::from(c).checked_sub(1)?)?;
        let names = std::iter::once(&civ.plural).chain(civ.names.first());
        let name = names.map(|n| n.trim()).find(|n| !n.is_empty());
        name.map(str::to_string)
    };
    let alive = (1..8u8).filter(|&c| world.civ_alive(c));
    (found.civs, found.sides) = alive.filter_map(|c| Some((c, side(c)?))).unzip();
    let decides = sav.objectives.and_then(|o| o.protagonist());
    found.decides = decides.and_then(|c| u8::try_from(c).ok());
    let names: Vec<&str> = found.sides.iter().map(String::as_str).collect();
    let meant = super::meant::meant(&found.path, &names);
    // As the page chooses it: the file's, unless the author means others.
    let filed = (found.civs.iter()).position(|&c| world.human_mask & 1 << c != 0);
    let filed = filed.unwrap_or(0);
    let first = meant.first().copied().filter(|_| !meant.contains(&filed));
    found.meant = found.civs.get(first.unwrap_or(filed)).copied();
    found.side = side(sav.player_civ).unwrap_or_default();
    found.name = sav.scenario_name.clone();
    let own = found
        .name
        .clone()
        .unwrap_or_else(|| stem_of(&found.path).into());
    let told = intro::beside(home, &found.path, [&own, &spans[0], &spans[1]]);
    // A title of its author's own words is better than the file's name.
    let told = told.map(|t| t.title).filter(|t| !t.trim().is_empty());
    let told = told
        .filter(|t| *t != own)
        .or_else(|| in_readme(home, &found.path));
    found.name = found.name.or(told);
    found
}

/// The heading of the scenario's ReadMe, for a file without a name of its own.
fn in_readme(home: &Path, path: &str) -> Option<String> {
    let files = readme::beside(home, path);
    let line = files.iter().take(3).find_map(|file| {
        let mut lines = file.text()?.into_iter().map(|l| l.trim().to_string());
        lines.find(|l| !l.is_empty())
    })?;
    (4..=60).contains(&line.chars().count()).then_some(line)
}

/// The files of a folder that make a scenario what it is, by name and size: neither saved games nor reports.
fn made_of(home: &Path, folder: &str) -> Vec<(String, u64)> {
    let entries = std::fs::read_dir(home.join(folder)).into_iter().flatten();
    let one = |e: std::io::Result<std::fs::DirEntry>| {
        let e = e.ok()?;
        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
        let about = e.metadata().ok()?;
        let left = name.ends_with(".sav") || name == "report.txt" || !about.is_file();
        (!left).then_some((name, about.len()))
    };
    let mut all: Vec<_> = entries.filter_map(one).collect();
    all.sort();
    all
}

/// Whether `file` is one more start of the scenario whose own file is `own`: beside it or in a folder below, by the same
/// name; without a name, by the beginning of the file's.
fn belongs(own: &Found, file: &Found) -> bool {
    let (a, b) = (folder_of(&own.path), folder_of(&file.path));
    let within = b == a || b.strip_prefix(a).is_some_and(|rest| rest.starts_with('/'));
    if !within {
        return false;
    }
    match (&own.name, &file.name) {
        (Some(x), Some(y)) => x.trim().eq_ignore_ascii_case(y.trim()),
        (None, None) => {
            let (x, y) = (folded(stem_of(&own.path)), folded(stem_of(&file.path)));
            x.len() >= 4 && y.starts_with(&x)
        }
        _ => false,
    }
}

/// The end of a folder's path, from where it leaves those of the others.
fn apart(folder: &str, all: &[&str]) -> String {
    let parts: Vec<&str> = folder.split('/').collect();
    let same = |n: usize| {
        let part = |f: &&str| f.split('/').nth(n) == Some(parts[n]);
        all.iter().all(part)
    };
    let shared = (0..parts.len()).take_while(|&n| same(n)).count();
    parts[shared.min(parts.len() - 1)..].join("/")
}

/// The names without the words that all begin with: "Seeds (Hittites)" and "Seeds (Assyrians)" are Hittites and Assyrians.
fn without_the_common(names: Vec<String>) -> Vec<String> {
    let words = |n: &String| n.split(' ').map(str::to_string).collect::<Vec<_>>();
    let all: Vec<Vec<String>> = names.iter().map(words).collect();
    let same = |&k: &usize| {
        all.iter()
            .all(|n| n.get(k).is_some() && n.get(k) == all[0].get(k))
    };
    let shared = (0..).take_while(same).count();
    let bare = |n: &Vec<String>| {
        let rest = n[shared..].join(" ");
        let signs = |c: char| !c.is_alphanumeric();
        rest.trim_matches(signs).to_string()
    };
    let short: Vec<String> = all.iter().map(bare).collect();
    // One may have nothing else, and two may come to the same.
    let odd = |n: &String| n.is_empty() || short.iter().filter(|m| *m == n).count() > 1;
    match short.iter().any(odd) {
        true => names,
        false => short,
    }
}

/// More than two scenarios of one name that begin in one year are versions of one, for other sides mostly: they share a card,
/// by the names of their folders.
fn in_versions(scenarios: Vec<Scenario>) -> Vec<Scenario> {
    let mut cards: Vec<Vec<Scenario>> = Vec::new();
    let of = |s: &Scenario| {
        let year = s.when.map(|months| months.div_euclid(12));
        // Without a place in time the same words will do.
        let words = s.dates.as_ref().map(|d| d.0.clone());
        (folded(&s.title), year, words.filter(|_| year.is_none()))
    };
    for s in scenarios {
        let same = |c: &&mut Vec<Scenario>| c[0].dates.is_some() && of(&c[0]) == of(&s);
        match cards.iter_mut().find(same) {
            Some(card) => card.push(s),
            None => cards.push(vec![s]),
        }
    }
    let one = |mut card: Vec<Scenario>| {
        if card.len() < 3 {
            return card;
        }
        card.sort_by_cached_key(|s| folder_of(s.path()).to_lowercase());
        let folders: Vec<String> = card.iter().map(|s| folder_of(s.path()).into()).collect();
        let all: Vec<&str> = folders.iter().map(String::as_str).collect();
        let names = without_the_common(folders.iter().map(|f| apart(f, &all)).collect());
        for (s, name) in card.iter_mut().zip(&names) {
            for start in &mut s.starts {
                start.version = Some(name.clone());
            }
        }
        let versions = card.len();
        let words: Vec<String> = card.iter().map(|s| s.words.clone()).collect();
        let pictured = card.iter().find(|s| s.picture.is_some());
        let picture = pictured.map(|s| (s.picture, s.picture_of.clone()));
        let starts = card.iter().flat_map(|s| s.starts.clone()).collect();
        let mut whole = card.swap_remove(0);
        if let Some((mark, of)) = picture {
            (whole.picture, whole.picture_of) = (mark, of);
        }
        (whole.versions, whole.words, whole.starts) = (versions, words.join(" "), starts);
        vec![whole]
    };
    cards.into_iter().flat_map(one).collect()
}

/// The scenarios of the installation `home`, saved games not among them.
pub fn catalogue(home: &Path) -> Catalogue {
    let root = home.canonicalize().ok().filter(|r| r.is_dir());
    let Some(root) = root.filter(|_| !home.as_os_str().is_empty()) else {
        return Catalogue::default();
    };
    let installed = client_rules_path(&root).ok().flatten().is_some();
    if !installed {
        return Catalogue::default();
    }
    let labels = child(&root, "Original").ok().flatten();
    let labels = labels.and_then(|dir| labels_in(home, &dir));
    let labels = labels.or_else(|| labels_in(home, &root));
    let mut files = list_files(home, &[".scn"], MOST_FILES);
    // A scenario's own file stands higher than those in the folders below.
    files.sort_by_key(|p| (p.matches('/').count(), p.to_ascii_lowercase()));
    let mut groups: Vec<Vec<Found>> = Vec::new();
    for path in files {
        let file = look(home, path, labels.as_ref());
        match groups.iter_mut().find(|g| belongs(&g[0], &file)) {
            Some(group) => group.push(file),
            None => groups.push(vec![file]),
        }
    }
    // A second copy of a whole scenario is no second scenario.
    let marks = |g: &[Found]| {
        let folder = folder_of(&g[0].path).len();
        let one = |f: &Found| (f.path[folder..].to_ascii_lowercase(), f.mark);
        g.iter().map(one).collect::<Vec<_>>()
    };
    let mut kept: Vec<Vec<Found>> = Vec::new();
    for group in groups {
        let made = |g: &[Found]| made_of(home, folder_of(&g[0].path));
        let same = |k: &Vec<Found>| marks(k) == marks(&group) && made(k) == made(&group);
        if !kept.iter().any(same) {
            kept.push(group);
        }
    }
    let scenarios: Vec<Scenario> = kept
        .into_iter()
        .map(|group| {
            let own = &group[0];
            let title = own.name.as_deref().map(str::trim).filter(|n| !n.is_empty());
            let title = title.unwrap_or(stem_of(&own.path)).to_string();
            let words = [title.as_str(), own.path.as_str(), &own.sides.join(" ")].join(" ");
            let picture = intro::title_file(home, &own.path);
            Scenario {
                picture: picture.map(|_| fingerprint(own.path.as_bytes())),
                picture_of: own.path.clone(),
                versions: 0,
                words: folded(&words),
                dates: own.dates.clone(),
                when: own.when,
                sides: own.sides.clone(),
                civs: own.civs.clone(),
                decides: own.decides,
                meant: own.meant,
                folder: None,
                title,
                starts: group
                    .into_iter()
                    .map(|f| Start {
                        path: f.path,
                        known_by: f.known_by,
                        side: f.side,
                        version: None,
                    })
                    .collect(),
            }
        })
        .collect();
    let mut scenarios = in_versions(scenarios);
    let titles: Vec<String> = scenarios.iter().map(|s| folded(&s.title)).collect();
    let folders: Vec<String> = (scenarios.iter())
        .map(|s| folder_of(s.path()).to_string())
        .collect();
    for (n, s) in scenarios.iter_mut().enumerate() {
        let alike = (0..titles.len()).filter(|&k| titles[k] == titles[n]);
        let alike: Vec<&str> = alike.map(|k| folders[k].as_str()).collect();
        if alike.len() > 1 {
            s.folder = Some(apart(&folders[n], &alike));
        }
    }
    // Of two with one name that with a picture comes first.
    scenarios.sort_by_cached_key(|s| {
        let bare = s.picture.is_none();
        (folded(&s.title), bare, s.path().to_string())
    });
    Catalogue {
        installed,
        scenarios,
    }
}

/// The part of a picture that fills `room`, never enlarged; of what is too high the part `above` goes at the top.
pub fn filling(picture: &RgbaImage, room: (u32, u32), above: f64) -> RgbaImage {
    let (w, h) = picture.dimensions();
    let (rw, rh) = (f64::from(room.0.max(1)), f64::from(room.1.max(1)));
    let by = (f64::from(w) / rw).min(f64::from(h) / rh);
    let side = |v: f64, most: u32| ((v * by).round() as u32).clamp(1, most);
    let (cw, ch) = (side(rw, w), side(rh, h));
    let (x, y) = ((w - cw) / 2, (f64::from(h - ch) * above) as u32);
    let part = imageops::crop_imm(picture, x, y, cw, ch).to_image();
    if cw <= room.0 {
        return part;
    }
    imageops::resize(&part, room.0, room.1, imageops::FilterType::Triangle)
}

fn toward(p: &mut Rgba<u8>, dark: [u8; 3], light: f64) {
    for (c, d) in p.0.iter_mut().zip(dark) {
        *c = (f64::from(d) + (f64::from(*c) - f64::from(d)) * light).round() as u8;
    }
    p[3] = 255;
}

fn smooth(from: f64, to: f64, v: f64) -> f64 {
    let t = ((v - from) / (to - from)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}

/// The whole picture as high as `room`, at its right, and as wide as it is then. At its sides and below it sinks into the
/// `dark`, over a shadow of itself without any detail. Enlarged it is smooth: old pictures of 256 colours have their
/// shades in dots, which are drawn together.
pub fn banner(picture: &RgbaImage, room: (u32, u32), dark: [u8; 3]) -> RgbaImage {
    let (w, h) = (room.0.max(1), room.1.max(1));
    let shade = imageops::resize(
        &filling(picture, room, 0.5),
        12,
        4,
        imageops::FilterType::Triangle,
    );
    let mut out = imageops::resize(&shade, w, h, imageops::FilterType::CatmullRom);
    let by = f64::from(h) / f64::from(picture.height().max(1));
    let wide = ((f64::from(picture.width()) * by).round() as u32).clamp(1, w);
    // Of one that is wider than the room, the middle.
    let kept = ((f64::from(wide) / by).round() as u32).clamp(1, picture.width());
    let left = (picture.width() - kept) / 2;
    let part = imageops::crop_imm(picture, left, 0, kept, picture.height()).to_image();
    let calm = imageops::blur(&part, 0.7);
    let whole = imageops::resize(&calm, wide, h, imageops::FilterType::CatmullRom);
    // A little room at the right, as far as the picture does not need it.
    let at = (w - wide).min((w - wide) / 2 + w / 6);
    for (x, y, p) in out.enumerate_pixels_mut() {
        let across = f64::from(x) / f64::from(w);
        let down = f64::from(y) / f64::from(h);
        let below = 1. - smooth(0.68, 1., down);
        toward(p, dark, 0.3 * smooth(0.1, 0.7, across) * below);
        if let Some(q) = x.checked_sub(at).filter(|&q| q < wide) {
            let q_across = f64::from(q) / f64::from(wide);
            // The left side lies under the words and fades over a longer way.
            let sides = smooth(0., 0.3, q_across) * (1. - smooth(0.88, 1., q_across));
            let cover = sides * below;
            for (under, over) in p.0.iter_mut().zip(whole.get_pixel(q, y).0).take(3) {
                let mixed = f64::from(*under) * (1. - cover) + f64::from(over) * cover;
                *under = mixed.round() as u8;
            }
        }
        p[3] = 255;
    }
    out
}

/// The picture filling `room`, sinking into the `dark` at its left, where words stand, and a little at its foot.
pub fn beside_words(picture: &RgbaImage, room: (u32, u32), dark: [u8; 3]) -> RgbaImage {
    let (w, h) = (room.0.max(1), room.1.max(1));
    let part = filling(picture, (w, h), 1. / 3.);
    let mut out = match part.dimensions() == (w, h) {
        true => part,
        // A small one is enlarged as in [`banner`].
        false => {
            let calm = imageops::blur(&part, 0.7);
            imageops::resize(&calm, w, h, imageops::FilterType::CatmullRom)
        }
    };
    for (x, y, p) in out.enumerate_pixels_mut() {
        let across = f64::from(x) / f64::from(w);
        let down = f64::from(y) / f64::from(h);
        let light = smooth(0., 0.5, across) * (1. - 0.5 * smooth(0.75, 1., down));
        toward(p, dark, light);
    }
    out
}

/// The picture as a ground for a box in front of it, of which so much is left before
/// this colour.
pub fn dim(picture: &RgbaImage, dark: [u8; 3], left: f64) -> RgbaImage {
    let mut out = imageops::blur(picture, 1.2);
    for p in out.pixels_mut() {
        toward(p, dark, left);
    }
    out
}

/// The scenes of `Intro.dll` that the start screen and the boxes of a new game have; which goes where is our choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum Scene {
    Planet = 902,
    Arena = 903,
    Joust = 904,
    Riders = 905,
    Palace = 908,
    Book = 909,
    Crags = 910,
    Rocks = 911,
    Night = 912,
    Fire = 913,
}

impl Scene {
    pub const ALL: [Scene; 10] = [
        Scene::Planet,
        Scene::Arena,
        Scene::Joust,
        Scene::Riders,
        Scene::Palace,
        Scene::Book,
        Scene::Crags,
        Scene::Rocks,
        Scene::Night,
        Scene::Fire,
    ];
}

/// The Earth in `ss.dll`, where the scenes are missing.
const EARTH: u32 = 499;
const LARGEST: u32 = 2048;

fn in_library(home: &Path, file: &str, number: u32) -> Option<RgbaImage> {
    let root = home.canonicalize().ok()?;
    let library = read(&contained(&root, child(&root, file).ok()??).ok()?).ok()?;
    let picture = decode(gifs(&library)?.get(&number)?).ok()?;
    let (w, h) = picture.dimensions();
    (w.min(h) >= 64 && w.max(h) <= LARGEST).then_some(picture)
}

/// A scene of the installation; without it a planet of our own.
pub fn scene(home: &Path, which: Scene) -> RgbaImage {
    let there = !home.as_os_str().is_empty();
    let found = there.then(|| {
        in_library(home, "Intro.dll", which as u32).or_else(|| in_library(home, "ss.dll", EARTH))
    });
    found.flatten().unwrap_or_else(own_planet)
}

/// Stars over the edge of a planet: ours, for whoever has no installation.
pub fn own_planet() -> RgbaImage {
    let (w, h) = (960, 432);
    let (cx, cy, r) = (620., 1240., 960.);
    let mut out = RgbaImage::from_fn(w, h, |x, y| {
        let (dx, dy) = (f64::from(x) - cx, f64::from(y) - cy);
        let from_edge = r - dx.hypot(dy);
        // Lit from the upper right.
        let sun = (0.45 + 0.55 * (dx / r)).clamp(0., 1.);
        let (glow, base) = if from_edge > 0. {
            let sea = (from_edge / 260.).min(1.);
            let bands = (dx / 47. + (dy / 19.).sin() * 1.7).sin() * (dy / 31.).cos();
            let cloud = (bands * 0.5 + 0.5).powi(3) * 0.5;
            let land = [26., 70. + 34. * cloud, 104. + 60. * cloud];
            (
                (-from_edge / 34.).exp(),
                land.map(|c| c * (1. - 0.6 * sea) + 90. * cloud * (1. - sea)),
            )
        } else {
            ((from_edge / 26.).exp(), [8., 11., 20.])
        };
        let light = [120., 190., 255.];
        let mix =
            |n: usize| (base[n] * (0.35 + 0.65 * sun) + light[n] * glow * sun).min(255.) as u8;
        Rgba([mix(0), mix(1), mix(2), 255])
    });
    let mut n = 0x2545_f491_u32;
    for _ in 0..240 {
        n ^= n << 13;
        n ^= n >> 17;
        n ^= n << 5;
        let (x, y) = (n % w, (n >> 12) % h);
        if (f64::from(x) - cx).hypot(f64::from(y) - cy) > r + 30. {
            let c = 90 + (n >> 24) as u8 / 2;
            out.put_pixel(x, y, Rgba([c, c, c, 255]));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_fills_its_room_and_is_never_enlarged() {
        let of = |w, h| RgbaImage::from_pixel(w, h, Rgba([200, 100, 50, 255]));
        assert_eq!(
            filling(&of(640, 420), (180, 100), 0.5).dimensions(),
            (180, 100)
        );
        assert_eq!(
            filling(&of(90, 400), (180, 100), 0.5).dimensions(),
            (90, 50)
        );
        assert_eq!(filling(&of(1, 1), (180, 100), 0.5).dimensions(), (1, 1));
        // The whole picture stands in the banner, and its ends are dark.
        let out = banner(&of(150, 100), (600, 200), [1, 2, 3]);
        assert_eq!(out.dimensions(), (600, 200));
        assert_eq!(out.get_pixel(0, 90).0, [1, 2, 3, 255]);
        assert!(out.get_pixel(400, 90)[0] > 190);
        assert!(out.get_pixel(400, 199)[0] < 4 && out.get_pixel(599, 90)[0] < 90);
        // One that is wider than its room, and one of no size at all.
        assert_eq!(
            banner(&of(900, 60), (300, 100), [0; 3]).dimensions(),
            (300, 100)
        );
        assert_eq!(banner(&of(1, 1), (9, 7), [0; 3]).dimensions(), (9, 7));
    }

    #[test]
    fn a_folder_without_the_game_has_no_scenarios() {
        let home = tempfile::tempdir().unwrap();
        std::fs::create_dir(home.path().join("Mine")).unwrap();
        std::fs::write(home.path().join("Mine/a.scn"), b"no scenario").unwrap();
        assert_eq!(catalogue(home.path()), Catalogue::default());
        assert_eq!(catalogue(Path::new("")), Catalogue::default());
        std::fs::write(home.path().join("Rules.txt"), b"").unwrap();
        let found = catalogue(home.path());
        assert!(found.installed);
        // What cannot be read has a card with the file's name.
        let titles: Vec<&str> = found.scenarios.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(titles, ["a"]);
        assert_eq!(found.scenarios[0].lines(), [""]);
    }

    /// Two with one name say where they lie, from where their folders differ; that with a picture stands first.
    #[test]
    fn two_with_one_name_can_be_told_apart() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("Rules.txt"), b"").unwrap();
        for (folder, text) in [("Old/One", "1"), ("Old/Two", "22"), ("New/Three", "333")] {
            let folder = home.path().join("Scenario").join(folder);
            std::fs::create_dir_all(&folder).unwrap();
            std::fs::write(folder.join("Colony.scn"), text).unwrap();
            if text == "22" {
                let picture = RgbaImage::from_pixel(40, 40, Rgba([9, 9, 9, 255]));
                let picture = image::DynamicImage::ImageRgba8(picture).into_rgb8();
                picture
                    .save_with_format(folder.join("Title.gif"), image::ImageFormat::Gif)
                    .unwrap();
            }
        }
        let found = catalogue(home.path());
        let folders = found.scenarios.iter().map(|s| s.folder.clone().unwrap());
        assert_eq!(
            folders.collect::<Vec<_>>(),
            ["Old/Two", "New/Three", "Old/One"]
        );
        assert!(found.scenarios[0].picture.is_some());
        assert_eq!(apart("A/B", &["A/B", "A/B/C"]), "B");
        assert_eq!(apart("A/B/C", &["A/B", "A/B/C"]), "C");
    }

    #[test]
    fn versions_of_one_scenario_share_a_card() {
        let home = tempfile::tempdir().unwrap();
        std::fs::write(home.path().join("Rules.txt"), b"").unwrap();
        let mut save = engine::tests_support::synthetic_save_bytes();
        save[660] = 0x50;
        save.extend([0; 1453 + 60 + 100]);
        let put = |folder: &str, file: &str, turn: u8| {
            let folder = home.path().join("Scenario").join(folder);
            std::fs::create_dir_all(&folder).unwrap();
            let mut save = save.clone();
            save[668] = turn;
            std::fs::write(folder.join(file), save).unwrap();
            // Else one would be a copy of the other.
            std::fs::write(folder.join("note.txt"), folder.to_string_lossy().as_bytes()).unwrap();
            folder
        };
        put("Seeds (Hittites)", "Seeds.scn", 1);
        put("Seeds (Assyrians)", "Seeds.scn", 1);
        assert_eq!(catalogue(home.path()).scenarios.len(), 2, "two stay two");
        let pictured = put("Seeds Roving", "Seeds.scn", 1);
        let picture = RgbaImage::from_pixel(40, 40, Rgba([9, 9, 9, 255]));
        picture.save(pictured.join("Title.gif")).unwrap();
        // Another year, and another name.
        put("Seeds later", "Seeds.scn", 90);
        put("Other", "Other.scn", 1);
        let found = catalogue(home.path());
        let titles: Vec<&str> = found.scenarios.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(titles, ["Other", "Seeds", "Seeds"]);
        let card = found.scenarios.iter().find(|s| s.versions > 0).unwrap();
        assert_eq!(card.versions, 3);
        let names = card.starts.iter().map(|s| s.version.as_deref().unwrap());
        let names: Vec<&str> = names.collect();
        assert_eq!(names, ["Assyrians", "Hittites", "Roving"]);
        assert!(card.lines()[1..]
            .iter()
            .any(|l| l.ends_with(" · 3 versions")));
        assert!(card.answers("hittites") && card.answers("roving"));
        assert!(card.picture_of.contains("Roving"));
        assert!(intro::title_image(home.path(), &card.picture_of).is_some());
        let short = |names: &[&str]| {
            without_the_common(names.iter().map(|n| n.to_string()).collect()).join("|")
        };
        assert_eq!(short(&["A", "A (b)", "A c"]), "A|A (b)|A c");
        assert_eq!(short(&["A (b)", "A b", "A c"]), "A (b)|A b|A c");
        for start in &card.starts {
            assert_eq!(found.of(&start.path), found.of(card.path()));
        }
    }

    #[test]
    fn the_installed_scenarios_have_one_card_each_by_their_own_names() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
            return;
        };
        let found = catalogue(&home);
        let files = list_files(&home, &[".scn"], MOST_FILES);
        for path in &files {
            // Each file is on a card, or is a copy of one that is.
            let copy = |s: &Start| {
                let file = |p: &str| std::fs::read(home.join(p)).unwrap();
                file(&s.path) == file(path)
            };
            let mut starts = found.scenarios.iter().flat_map(|s| &s.starts);
            assert!(found.of(path).is_some() || starts.any(copy), "{path}");
        }
        for s in &found.scenarios {
            assert!(s
                .starts
                .iter()
                .all(|t| !t.path.to_ascii_lowercase().ends_with(".sav")));
            assert!(s.dates.is_some() && !s.sides.is_empty(), "{}", s.title);
            assert!(s.answers(&s.title.to_uppercase()) && !s.answers("no such words"));
            assert_eq!(
                s.picture.is_some(),
                intro::title_image(&home, &s.picture_of).is_some()
            );
        }
        if let Some(rome) = found.of("FallRome/ROMFALL.scn") {
            let rome = &found.scenarios[rome];
            assert_eq!(rome.title, "Fall of the Roman Empire");
            assert_eq!(rome.starts.len(), 8);
            assert!(rome.answers("huns rom"));
            let named = found.scenarios.iter().filter(|s| s.title == rome.title);
            assert_eq!(named.count(), 1);
        }
    }

    #[test]
    fn every_scene_is_there_with_and_without_an_installation() {
        let home = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from);
        for which in Scene::ALL {
            assert_eq!(scene(Path::new(""), which).dimensions(), (960, 432));
            if let Some(home) = &home {
                assert_ne!(scene(home, which).dimensions(), (960, 432));
            }
        }
        let broken = tempfile::tempdir().unwrap();
        std::fs::write(broken.path().join("Intro.dll"), [0xff; 4096]).unwrap();
        assert_eq!(scene(broken.path(), Scene::Fire).dimensions(), (960, 432));
    }
}
