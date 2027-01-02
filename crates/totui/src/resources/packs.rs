//! Modpacks: folders with rules, pictures, sounds and texts of somebody's own, which take the place of a new game's.
//!
//! They lie in a folder `Mods` beside the saved games, or in one in the installation; each folder in it is one modpack.
//! Nothing is ever written to the installation. Most were made to be copied over the installation, so what they bring is
//! looked for a few folders deep: the first folder with a `Rules.txt` or with one of the game's pictures is the one that counts.
//!
//! What a modpack lacks is the game's own, of the kind that it is played with ([`engine::kinds`]). Rules of an older edition are
//! completed as those of an older scenario are. Programs are never run, and no file is opened but by the readers that the files
//! of scenarios go through. What cannot be used is said in a sentence.

use super::*;
use engine::kinds::Kind;
use engine::tribes::{Name, Pack as Word, NAME_CHARS};

pub mod zip;

/// So many modpacks are shown, and so many files of one are looked at.
const MOST_PACKS: usize = 60;
const MOST_FILES: usize = 5000;
const DEPTH: usize = 4;
/// No number of these tables is as large: the original keeps them in sixteen bits.
const LARGEST: i64 = 32_767;
const NUMBERED: [&str; 6] = [
    "@COSMIC",
    "@CIVILIZE",
    "@IMPROVE",
    "@UNITS",
    "@TERRAIN",
    "@GOVERNMENTS",
];

/// The pictures that a modpack may bring, by the words for them.
const PICTURES: [(&str, &str); 8] = [
    ("units", "units"),
    ("cities", "cities"),
    ("terrain1", "land"),
    ("terrain2", "land"),
    ("people", "citizens"),
    ("icons", "icons"),
    ("city", "city window"),
    ("dialog", "boxes"),
];

/// One Rules file, and the kind of game that it is for.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Own {
    kind: Kind,
    path: PathBuf,
    /// They are of an edition before Test of Time.
    old: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Modpack {
    /// What it is called on its card.
    pub title: String,
    /// The same as short as the saved games keep it.
    pub name: String,
    /// Its ReadMe says that it is for one scenario: then its rules and units are that one's.
    pub for_a_scenario: bool,
    /// What its ReadMe begins with.
    pub about: Option<String>,
    /// Who made it, by the last words of its ReadMe.
    pub by: Option<String>,
    pub readme: Vec<readme::ReadMe>,
    /// What it changes, in a player's words: "rules, units, sounds".
    pub changes: Vec<&'static str>,
    /// What it brings and this game does not use.
    pub unused: Vec<String>,
    /// It lives by its scripts: without them its story is missing.
    pub scripted: bool,
    /// Why it cannot be played.
    pub fault: Option<String>,
    /// The folder of its files, and the one that they may not lead out of.
    folder: PathBuf,
    root: PathBuf,
    own: Vec<Own>,
}

/// An archive in our own folder that waits to be unpacked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Archive {
    pub name: String,
    pub path: PathBuf,
    /// It is one that this program can unpack.
    pub zip: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    pub packs: Vec<Modpack>,
    pub archives: Vec<Archive>,
}

/// Our own folder for modpacks: beside that of the saved games.
pub fn own_folder(saves: &Path) -> PathBuf {
    saves.parent().unwrap_or(saves).join("Mods")
}

/// The entries of a folder by name, without links.
fn entries(folder: &Path) -> Vec<(String, PathBuf, bool)> {
    let mut all: Vec<_> = fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .take(MOST_FILES)
        .filter_map(|e| {
            let kind = e.file_type().ok()?;
            let name = e.file_name().to_str()?.to_string();
            (kind.is_dir() || kind.is_file()).then(|| (name, e.path(), kind.is_dir()))
        })
        .collect();
    all.sort_by_key(|(name, _, _)| name.to_lowercase());
    all
}

/// Every modpack and every archive there is.
pub fn find(home: &Path, saves: &Path) -> Found {
    find_in(home, Some(own_folder(saves)))
}

/// The same with `own` as our own folder, or with that of the installation alone.
pub fn find_in(home: &Path, own: Option<PathBuf>) -> Found {
    let mut found = Found::default();
    let installed = home
        .canonicalize()
        .ok()
        .filter(|_| !home.as_os_str().is_empty());
    let installed = installed.and_then(|root| folder_in(&root, "Mods").ok()?);
    for (folder, ours) in [(own, true), (installed, false)] {
        let Some(folder) = folder.and_then(|f| f.canonicalize().ok()) else {
            continue;
        };
        for (name, path, is_folder) in entries(&folder) {
            if name.starts_with('.') {
                continue;
            }
            if is_folder && found.packs.len() < MOST_PACKS {
                let known = found.packs.iter().any(|p| p.name == called(&name));
                found.packs.extend((!known).then(|| look(&name, &path)));
            } else if ours && found.archives.len() < MOST_PACKS {
                let end = name.rsplit_once('.').map(|(_, end)| end.to_lowercase());
                if let Some(end) = end.filter(|e| matches!(e.as_str(), "zip" | "7z" | "rar")) {
                    found.archives.push(Archive {
                        name,
                        path,
                        zip: end == "zip",
                    });
                }
            }
        }
    }
    // First those that are a game of their own, last those that were made for one scenario.
    (found.packs).sort_by_key(|p| (p.fault.is_some(), p.for_a_scenario, p.own.is_empty()));
    found
}

/// Why the modpack of a game that has begun cannot be had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Gone {
    /// None of that name, and none with its mark.
    NotHere,
    /// One of that name with other rules, events or names of cities.
    Another,
    /// One of that name that cannot be played.
    Broken(String),
}

impl Gone {
    /// In a player's words; `put` says where its folder belongs.
    pub fn said(&self, name: &str, put: &Path) -> String {
        match self {
            Self::NotHere => format!("This game is played with the modpack {name}, which is not here. Put its folder into {}.", put.display()),
            Self::Another => format!("This game was begun with another edition of the modpack {name}: its rules, events or city names differ, so it cannot go on."),
            Self::Broken(why) => format!("This game is played with the modpack {name}. {why}"),
        }
    }
}

impl Found {
    /// The modpack of a game that has begun, as `load` reads it: by its name first, and a folder that has another name now by its mark.
    /// `None` where only its pictures are missing, which decide nothing.
    pub fn of_a_game<T>(
        &self,
        word: Word,
        kind: Kind,
        load: impl Fn(&Modpack) -> Result<(T, Word), String>,
    ) -> Result<Option<T>, Gone> {
        let named = |p: &&Modpack| p.name == word.name.as_str();
        let mut gone = Gone::NotHere;
        for pack in self.packs.iter().filter(named) {
            if !pack.kinds().contains(&kind) {
                continue;
            }
            match load(pack) {
                Ok((all, here)) if here.mark == word.mark => return Ok(Some(all)),
                Ok(_) => gone = Gone::Another,
                Err(why) => gone = Gone::Broken(why),
            }
        }
        if !word.rules() {
            return Ok(None);
        }
        for pack in self
            .packs
            .iter()
            .filter(|p| !named(p) && p.kinds().contains(&kind))
        {
            if let Ok((all, _)) = load(pack)
                .and_then(|l| (l.1.mark == word.mark).then_some(l).ok_or_else(String::new))
            {
                return Ok(Some(all));
            }
        }
        Err(gone)
    }

    /// The one that somebody means: by its short name, or by what its card says.
    pub fn named(&self, name: &str) -> Option<&Modpack> {
        let same = |a: &str| a.eq_ignore_ascii_case(name.trim());
        self.packs.iter().find(|p| same(&p.name) || same(&p.title))
    }
}

/// A folder's name as a modpack is called: without the number that a web page gave the file.
fn titled(folder: &str) -> String {
    let plain = match folder.split_once('-') {
        Some((number, rest)) if number.bytes().all(|b| b.is_ascii_digit()) => rest,
        _ => folder,
    };
    let plain = plain.replace('_', " ");
    let plain: String = plain.chars().filter(|c| !c.is_control()).collect();
    let words: Vec<String> = plain
        .split_whitespace()
        .enumerate()
        .map(|(n, w)| match w {
            "tot" => "ToT".into(),
            "a" | "and" | "at" | "for" | "in" | "of" | "the" if n > 0 => w.into(),
            w => {
                let mut letters = w.chars();
                let first = letters.next().map(|c| c.to_uppercase().to_string());
                first.unwrap_or_default() + letters.as_str()
            }
        })
        .collect();
    match words.join(" ") {
        none if none.is_empty() => "Modpack".into(),
        title => title,
    }
}

/// The same with as many whole words as a saved game has room for.
fn called(folder: &str) -> String {
    let mut name = String::new();
    for word in titled(folder).split(' ') {
        let more = if name.is_empty() {
            word.into()
        } else {
            format!("{name} {word}")
        };
        if more.chars().count() > NAME_CHARS {
            break;
        }
        name = more;
    }
    match name.is_empty() {
        true => titled(folder).chars().take(NAME_CHARS).collect(),
        false => name,
    }
}

/// What the files of a modpack are, and the folder that counts.
#[derive(Default)]
struct Walk {
    counts: Option<PathBuf>,
    count: usize,
    scripts: usize,
    programs: usize,
    saves: usize,
    films: usize,
    music: bool,
}

fn is_rules(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.starts_with("rules") && name.ends_with(".txt")
}

fn is_picture(name: &str, key: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let rest = name.strip_prefix(key);
    matches!(rest, Some(".bmp" | ".gif"))
}

impl Walk {
    fn of(root: &Path) -> Self {
        let mut walk = Self::default();
        let mut folders = vec![root.to_path_buf()];
        for depth in 0..=DEPTH {
            let mut below = Vec::new();
            for folder in std::mem::take(&mut folders) {
                let all = entries(&folder);
                let counts = all.iter().any(|(name, _, is_folder)| {
                    !is_folder && (is_rules(name) || PICTURES.iter().any(|p| is_picture(name, p.0)))
                });
                if counts && walk.counts.is_none() {
                    walk.counts = Some(folder);
                }
                for (name, path, is_folder) in all {
                    if is_folder {
                        walk.music |= name.eq_ignore_ascii_case("music");
                        below.push(path);
                        continue;
                    }
                    walk.count += 1;
                    let end = name.rsplit_once('.').map(|(_, e)| e.to_lowercase());
                    match end.as_deref() {
                        Some("lua") => walk.scripts += 1,
                        Some(end) if zip::PROGRAMS.contains(&end) => walk.programs += 1,
                        Some("sav" | "scn" | "net") => walk.saves += 1,
                        Some("avi") => walk.films += 1,
                        _ => {}
                    }
                }
                if walk.count > MOST_FILES {
                    return walk;
                }
            }
            if depth < DEPTH {
                folders = below;
            }
        }
        walk
    }

    fn unused(&self) -> Vec<String> {
        let some = |n: usize, one: &str, many: &str| match n {
            0 => None,
            1 => Some(format!("one {one}")),
            n => Some(format!("{n} {many}")),
        };
        [
            some(self.scripts, "Lua script", "Lua scripts"),
            some(
                self.saves,
                "saved game or scenario",
                "saved games or scenarios",
            ),
            some(self.films, "film", "films"),
            some(self.programs, "program", "programs"),
        ]
        .into_iter()
        .flatten()
        .collect()
    }
}

/// The kind of game that rules are for: by the file's name, by the worlds they have, by the folder they lie in.
fn kind_of(name: &str, folder: &Path, rules: &tot_kit::Rules) -> Kind {
    let named = |words: &str| {
        let words = words.to_lowercase();
        [
            ("extended", Kind::Extended),
            ("scifi", Kind::ScienceFiction),
            ("fantasy", Kind::Fantasy),
        ]
        .into_iter()
        .find(|(word, _)| words.contains(word))
        .map(|(_, kind)| kind)
    };
    let folder = folder.file_name().map(|n| n.to_string_lossy().into_owned());
    match engine::further_maps::recipes(rules).len() {
        0 => Kind::Original,
        1 => Kind::Extended,
        _ => named(name)
            .or_else(|| named(&folder.unwrap_or_default()))
            .unwrap_or(Kind::ScienceFiction),
    }
}

/// The Rules of a file, or the sentence that says what is wrong with it and where.
fn rules_of(path: &Path) -> Result<tot_kit::Rules, String> {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let cannot = |why: String| format!("Its {name} cannot be read: {why}.");
    let bytes = read(path).map_err(cannot)?;
    let text = tot_kit::latin1(&bytes);
    let (mut sections, mut numbered) = (0, false);
    for (n, line) in text.lines().enumerate() {
        let wrong = |why: &str| Err(cannot(format!("line {}, {why}", n + 1)));
        if line.contains('\0') {
            return wrong("is no text");
        }
        if line.len() > 2000 {
            return wrong("is too long");
        }
        if line.starts_with('@') {
            sections += 1;
            let name = line.trim_end();
            numbered = NUMBERED.iter().any(|s| s.eq_ignore_ascii_case(name));
        }
        let said = line.split(';').next().unwrap_or(line);
        // Masks are long rows of 0 and 1.
        let number = |word: &str| {
            let word = word.trim().trim_end_matches(['.', 'a', 'd', 'h', 'f']);
            let digits = word.strip_prefix('-').unwrap_or(word);
            let plain = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
            let mask = digits.len() >= 7 && digits.bytes().all(|b| matches!(b, b'0' | b'1'));
            plain && !mask && digits.parse::<i64>().map_or(true, |n| n > LARGEST)
        };
        if numbered && said.split(',').any(number) {
            return wrong("has a number that is too large");
        }
    }
    if sections == 0 {
        return Err(cannot("it has no table".into()));
    }
    Ok(tot_kit::parse_rules(&text))
}

/// The first line of a ReadMe that says something, and the name that stands at its end.
fn told(readme: &[readme::ReadMe]) -> (Option<String>, Option<String>) {
    let Some(text) = readme.iter().find_map(readme::ReadMe::text) else {
        return (None, None);
    };
    let says = |p: &&String| {
        let letters = p.chars().filter(|c| c.is_alphabetic()).count();
        letters * 2 >= p.chars().filter(|c| !c.is_whitespace()).count() && !p.contains('|')
    };
    let first = text.iter().find(says).map(|p| {
        let end = p.find(". ").or(p.find("! ")).map_or(p.len(), |i| i + 1);
        p[..end].trim().to_string()
    });
    let name = |p: &&String| {
        let p = p.trim().trim_start_matches(['-', '~', ' ']);
        let words = p.split_whitespace().count();
        let ends = p.ends_with(['.', ':', ';', '!', '?', ',']);
        let lower = p.to_lowercase();
        let greets = ["regards", "thank", "enjoy", "cheers"]
            .iter()
            .any(|g| lower.contains(g));
        (1..=4).contains(&words)
            && p.chars().count() <= 40
            && !ends
            && !greets
            && !p.contains(['/', '@'])
    };
    let end = text.iter().rev().filter(|p| !p.is_empty()).take(3);
    let by = end.filter(says).find(name);
    let by = by.map(|p| p.trim().trim_start_matches(['-', '~', ' ']).to_string());
    let by = by.filter(|by| Some(by) != first.as_ref());
    (first, by)
}

/// What there is in the folder of a modpack. Of the pictures only the names are looked at.
fn look(folder: &str, root: &Path) -> Modpack {
    let walk = Walk::of(root);
    let mut pack = Modpack {
        title: titled(folder),
        name: called(folder),
        for_a_scenario: false,
        about: None,
        by: None,
        readme: Vec::new(),
        changes: Vec::new(),
        unused: walk.unused(),
        scripted: walk.scripts > 0,
        fault: None,
        folder: walk.counts.clone().unwrap_or_else(|| root.to_path_buf()),
        root: root.to_path_buf(),
        own: Vec::new(),
    };
    // The ReadMe lies beside the files, or in one of the folders above them.
    let above = pack.folder.ancestors().take_while(|a| a.starts_with(root));
    for folder in above {
        let within = folder.strip_prefix(root).unwrap_or(folder);
        let files = readme::in_folder(root, &within.to_string_lossy(), "");
        pack.readme.extend(files);
    }
    (pack.about, pack.by) = told(&pack.readme);
    let about = pack.about.as_deref().unwrap_or_default().to_lowercase();
    pack.for_a_scenario = about.contains("scenario") && !about.contains("not a scenario");
    if walk.counts.is_none() {
        pack.fault = Some("It has no Rules.txt and none of the game's pictures.".into());
        return pack;
    }
    let all = entries(&pack.folder);
    let here = |name: &str| all.iter().any(|e| !e.2 && e.0.eq_ignore_ascii_case(name));
    for (name, path, _) in all.iter().filter(|e| !e.2 && is_rules(&e.0)) {
        match rules_of(path) {
            Ok(rules) => {
                let more = rules.section("UNITS").map_or(0, |s| s.rows.len());
                let more = (80..more).filter(|&t| rules.unit_domain(t).is_some());
                let more = more.filter(|&t| rules.unit_role(t).is_some()).count();
                if more > 0 && pack.own.is_empty() {
                    let more = format!("{more} unit types beyond the original's 80");
                    pack.unused.push(more);
                }
                let kind = kind_of(name, &pack.folder, &rules);
                if pack.own.iter().all(|o| o.kind != kind) {
                    pack.own.push(Own {
                        kind,
                        path: path.clone(),
                        old: rules.section("UNITS_ADVANCED").is_none(),
                    });
                }
            }
            Err(why) => pack.fault = Some(why),
        }
    }
    pack.own.sort_by_key(|o| o.kind as u8);
    let mut changes = Vec::new();
    if !pack.own.is_empty() {
        changes.push("rules");
    }
    for (key, words) in PICTURES {
        let there = all.iter().any(|e| !e.2 && is_picture(&e.0, key));
        if there && !changes.contains(&words) {
            changes.push(words);
        }
    }
    if here("City.txt") {
        changes.push("city names");
    }
    if here("Events.txt") && !pack.own.is_empty() {
        changes.push("events");
    }
    if here("Describe.txt") {
        changes.push("Civilopedia");
    }
    if all.iter().any(|e| e.2 && e.0.eq_ignore_ascii_case("sound")) {
        changes.push("sounds");
    }
    if walk.music {
        changes.push("music");
    }
    pack.changes = changes;
    pack
}

/// Letters and digits alone, to compare what two authors write.
fn bare(words: &str) -> String {
    let letters = words.chars().filter(|c| c.is_alphanumeric());
    letters.flat_map(char::to_lowercase).collect()
}

impl Modpack {
    /// Whether its ReadMe names the scenario of this title as the one it is for.
    pub fn is_for(&self, title: &str) -> bool {
        let (about, title) = (self.about.as_deref().unwrap_or_default(), bare(title));
        self.for_a_scenario && title.chars().count() >= 4 && bare(about).contains(&title)
    }

    /// Whether it brings pictures of the map.
    pub fn has_pictures(&self) -> bool {
        self.changes
            .iter()
            .any(|c| matches!(*c, "units" | "cities" | "land"))
    }

    /// The kinds of game it can be played with: those that its rules are for, or any if it has none.
    pub fn kinds(&self) -> Vec<Kind> {
        match self.own.is_empty() {
            true => Kind::ALL.to_vec(),
            false => self.own.iter().map(|o| o.kind).collect(),
        }
    }

    /// Its rules are of an edition before Test of Time.
    pub fn is_old(&self) -> bool {
        self.own.iter().any(|o| o.old)
    }

    /// Some of its units, side by side on ground of this colour, for its card.
    pub fn picture(&self, w: u32, h: u32, [r, g, b]: [u8; 3]) -> Option<RgbaImage> {
        let path = self.file(&["units.bmp", "units.gif"]).ok()??;
        let mut sheet = decode(&read(&path).ok()?).ok()?;
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("gif"))
        {
            sheet = old_sheets::modern("units", &sheet, None);
        }
        let mut out = RgbaImage::from_pixel(w, h, image::Rgba([r, g, b, 255]));
        let ground = Mask {
            keyed: true,
            unit: true,
            ..Default::default()
        };
        let mut x = 6;
        // One of each of several ages: every third, from the first soldier on.
        for n in (2..63).step_by(3) {
            let (column, row) = (n % 9, n / 9);
            let cell = Rect {
                x: 1 + 65 * column,
                y: 1 + 65 * row,
                w: 64,
                h: 64,
            };
            let Ok(unit) = super::crop(&sheet, cell, ground) else {
                continue;
            };
            if x + 64 > w {
                break;
            }
            image::imageops::overlay(&mut out, &unit, x.into(), i64::from(h) - 66);
            x += 62;
        }
        (x > 6).then_some(out)
    }

    /// A file of the folder that counts, in any case of its letters.
    fn file(&self, names: &[&str]) -> Result<Option<PathBuf>, String> {
        for name in names {
            if let Some(path) = child(&self.folder, name)? {
                return contained(&self.root, path).map(Some);
            }
        }
        Ok(None)
    }

    fn source(&self, path: &Path, bytes: &[u8], content: Option<u64>) -> Source {
        let within = path.strip_prefix(&self.root).unwrap_or(path);
        Source {
            relative: format!("mods/{}/{}", self.name, within.to_string_lossy()).replace('\\', "/"),
            bytes: bytes.len(),
            fingerprint: fingerprint(bytes),
            content,
        }
    }
}

impl Resources {
    /// The pictures of a modpack in place of those that are here, and nothing else of it: neither the rules nor what a saved
    /// game goes by.
    pub fn paint(&mut self, pack: &Modpack) -> Result<(), String> {
        let (sources, missing) = (self.sources.clone(), self.missing.clone());
        let painted = self.take_pictures(pack, pack.is_old());
        (self.sources, self.missing) = (sources, missing);
        painted
    }

    /// The files of a new game of this kind with those of a modpack in their place, and the word that a saved game keeps for it.
    pub fn load_pack(home: &Path, pack: &Modpack, kind: Kind) -> Result<(Self, Word), String> {
        if let Some(why) = &pack.fault {
            return Err(why.clone());
        }
        let mut all = Self::load_kind(home, kind)?;
        let name = Name::new(&pack.name)?;
        let own = pack.own.iter().find(|o| o.kind == kind);
        if own.is_none() && !pack.own.is_empty() {
            return Err(format!("{} has no rules for this kind of game.", pack.name));
        }
        // Pictures decide nothing: without them, or with others, a saved game goes on.
        let mut identity = all.identity();
        let mut mark = 0;
        let old = own.is_some_and(|o| o.old);
        if let Some(own) = own {
            mark = all.take_rules(pack, own, kind)?;
            identity = format!(
                "totengine-modpack 1\nkind {}\nmark {mark:016x}\n",
                kind.word()
            );
        }
        all.take_pictures(pack, old)?;
        if !old {
            let text = |names: &[&str]| -> Result<Option<String>, String> {
                let Some(path) = pack.file(names)? else {
                    return Ok(None);
                };
                Ok(read(&path).ok().map(|b| tot_kit::latin1(&b)))
            };
            let pedia = text(&["Describe.txt"])?.and_then(|t| tot_kit::Pedia::parse(&t).ok());
            all.pedia = pedia.or(all.pedia);
            let labels = text(&["Labels.txt"])?.and_then(|t| tot_kit::Labels::parse(&t));
            all.labels = labels.or(all.labels);
        }
        for sounds in [&mut all.sounds, &mut all.music] {
            sounds.add(crate::sounds::Place::Modpack, &pack.root, &pack.folder);
            if let Some(above) = pack.folder.parent().filter(|a| a.starts_with(&pack.root)) {
                sounds.add(crate::sounds::Place::BesideModpack, &pack.root, above);
            }
        }
        all.kept_identity = Some(identity);
        Ok((all, Word { mark, name }))
    }

    /// The rules of a modpack, its names of cities and its events; answers with the mark of all that decides the game.
    fn take_rules(&mut self, pack: &Modpack, own: &Own, kind: Kind) -> Result<u64, String> {
        let bytes = read(&own.path)?;
        let mut rules = rules_of(&own.path)?;
        if own.old {
            rules = tot_kit::old_save::modern_rules(&rules, &self.rules);
        }
        let cities = match pack.file(&["City.txt"])? {
            Some(path) => Some(read(&path)?),
            None => None,
        };
        rules.city_lists = match &cities {
            Some(text) => Some(tot_kit::latin1(text).into()),
            None => self.rules.city_lists.clone(),
        };
        kind.check_pack(&rules)
            .map_err(|why| format!("Its rules cannot be played: {why}."))?;
        let whole = tot_kit::emit_rules(&rules);
        let mut marks = vec![edition::of_text(whole.as_bytes())];
        marks.extend((rules.city_lists.iter()).map(|text| edition::of_text(text.as_bytes())));
        let content = Some(edition::of_text(&bytes));
        self.sources
            .insert("rules".into(), pack.source(&own.path, &bytes, content));
        if let Some(path) = pack.file(&["Events.txt"])? {
            let data = read(&path)?;
            let mark = edition::of_text(&data);
            self.kind_events = sets::events_of(&data, own.old);
            if self.kind_events.unreadable {
                return Err("Its Events.txt cannot be read.".into());
            }
            marks.push(mark);
            self.sources
                .insert("events".into(), pack.source(&path, &data, Some(mark)));
        } else if let Some(events) = self.sources.get("events") {
            marks.extend(events.content);
        }
        self.rules = rules;
        // Nought is for a modpack that decides nothing.
        Ok(edition::of_all(marks).max(1))
    }

    fn take_pictures(&mut self, pack: &Modpack, old: bool) -> Result<(), String> {
        let further = (3..=8).map(|n| format!("terrain{n}"));
        for key in ART_NAMES.map(String::from).into_iter().chain(further) {
            let names = [format!("{key}.bmp"), format!("{key}.gif")];
            let Some(path) = pack.file(&[&names[0], &names[1]])? else {
                continue;
            };
            let file = path.file_name().unwrap_or_default().to_string_lossy();
            let cannot = |why: String| format!("Its {file} cannot be read: {why}.");
            let bytes = read(&path).map_err(cannot)?;
            let mut sheet =
                decode(&bytes).map_err(|why| format!("Its {file} cannot be read: {why}."))?;
            // Pictures of an edition before Test of Time lie otherwise; only they are GIF files.
            if old && names[1].eq_ignore_ascii_case(&file) {
                let today = self.sheets.get(&key);
                sheet = old_sheets::modern(&key, &sheet, today);
            }
            self.missing.retain(|m| *m != key);
            self.sources
                .insert(key.clone(), pack.source(&path, &bytes, None));
            self.sheets.insert(key, sheet);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
