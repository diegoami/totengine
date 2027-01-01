//! The box before a scenario begins: what it is called, what its author tells (`resources/intro.rs`), whom one plays,
//! and the button to begin. What a player must know before that stands on this first page; the options and what is
//! different from the original have pages of their own. The same words of the author can be read during the game.
use super::scenario::ScenarioChoice;
use super::*;
use crate::resources::intro::{self, Introduction, Paragraph};
use crate::resources::readme::{self, ReadMe};
use engine::scenario::ENGINE_OPPONENTS;

/// A page of the box; the numbers count its screens.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Page {
    #[default]
    Front,
    /// The author's whole text, where the first page has no room for it.
    Words(usize),
    /// The ReadMe files, one after the other.
    Manual(usize),
    Options,
    /// The leader's sex and name ([`super::leader`]).
    Leader,
    Different(usize),
    /// The title picture as large as the box.
    Picture,
    /// Which of the scenario's own files it begins from.
    Starts(usize),
    /// Who knows this scenario: a program on each screen.
    Knowers(usize),
    /// The plan of one of them, and the screen of it.
    Plan(usize, usize),
}

/// What can be done with a program of that page.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Knower {
    /// The person takes its side, and it sits beside.
    Play,
    /// It plays its side, and the person looks on.
    Watch,
}

const ROOM: f64 = 600.;
const TOP: f64 = 176.;
/// From one line of the author's words to the next, and from one of the small lines.
const WORDS: f64 = 20.;
const SMALL: f64 = 18.;
const CIV_STEP: f64 = 34.;
/// From the difficulty to the barbarians under it.
const LEVEL_STEP: f64 = 28.;
const FOOT: f64 = 600.;
const FOOT_H: f64 = 42.;
/// So many start files on a screen of theirs.
const STARTS: usize = 11;
/// The most lines on the first page that a player must know; the author's words keep a few.
const MOST_NOTES: usize = 9;

/// With a title picture the box is wider by this at each side: the picture has the room at the right.
const WIDER: f64 = 152.;
const PICTURE_ROOM: (u32, u32) = (288, 288);
const PICTURE_LARGE: (u32, u32) = (904, 476);

/// How the names of a title picture begin; a mark of the picture follows, for the clients keep pictures by name.
pub(super) const TITLE: &str = "title-";

/// The title picture of the scenario, in two sizes.
pub(super) struct Picture {
    names: [String; 2],
    sprites: [atlas::Sprite; 2],
}

impl Picture {
    pub(super) fn of(home: &Path, path: &str) -> Option<std::rc::Rc<Self>> {
        let found = intro::title_picture(home, path)?;
        let mark = crate::resources::fingerprint(found.large.as_raw());
        let sprite = |i: image::RgbaImage| atlas::Sprite {
            w: i.width(),
            h: i.height(),
            rgba: i.into_raw(),
        };
        Some(std::rc::Rc::new(Self {
            names: ["small", "large"].map(|size| format!("{TITLE}{mark:016x}-{size}")),
            sprites: [found.small, found.large].map(sprite),
        }))
    }

    /// The small or the large one within `room`, at its left and top; the large one in the middle.
    fn draw(&self, which: usize, (x, y): (f64, f64), room: (u32, u32)) -> Draw {
        let sprite = &self.sprites[which];
        let (w, h) = intro::within((sprite.w, sprite.h), room);
        let (w, h) = (f64::from(w), f64::from(h));
        let left = match which {
            0 => x,
            _ => x + ((f64::from(room.0) - w) / 2.).floor(),
        };
        Draw::Sprite {
            x: left,
            y,
            w,
            h,
            sprite: self.names[which].clone(),
        }
    }

    fn height(&self) -> f64 {
        f64::from(intro::within((self.sprites[0].w, self.sprites[0].h), PICTURE_ROOM).1)
    }
}

/// A line on the screen, and whether it is centred.
pub(super) type Line = (String, bool);

/// One of a ReadMe's screens: the name of its file, and its lines.
pub(super) type Screen = (String, Vec<Line>);

fn plain_wrap(words: &str, size: u32, room: f64) -> Vec<String> {
    let whole = [Part {
        text: words.into(),
        color: style::TEXT.into(),
        bold: false,
    }];
    let lines = style::wrap_parts(&whole, size, room).into_iter();
    let line = |parts: Vec<Part>| parts.into_iter().map(|p| p.text).collect::<String>();
    lines.map(|l| line(l).trim_end().to_string()).collect()
}

/// The author's words in lines for `room`.
fn author_lines(text: &[Paragraph], room: f64) -> Vec<Line> {
    let lines = |p: &Paragraph| {
        let lines = plain_wrap(&p.text, style::TYPE_BODY, room).into_iter();
        lines.map(|l| (l, p.centred)).collect::<Vec<_>>()
    };
    text.iter().flat_map(lines).collect()
}

/// The ReadMe files in lines for `room`; one that cannot be read says so.
fn manual_lines(files: &[ReadMe], room: f64) -> Vec<Screen> {
    let lines = |file: &ReadMe| {
        let text = file.text().unwrap_or_else(|| {
            vec![
                "ToTEngine cannot show this file. It lies in the scenario's folder, for a program that reads it.".into(),
            ]
        });
        let wrapped = text.iter().flat_map(|p| match p.is_empty() {
            true => vec![String::new()],
            false => plain_wrap(p, style::TYPE_BODY, room),
        });
        (file.name.clone(), wrapped.map(|l| (l, false)).collect())
    };
    files.iter().map(lines).collect()
}

/// What an event waits for or does that this engine does not have, for somebody who has not read the file.
fn in_words(keywords: &str) -> String {
    let word = |k: &str| {
        let bare = k.split(" ×").next().unwrap_or(k);
        match bare {
            "TRANSPORT" => "opening or closing ways between the maps".into(),
            "ENDGAMEOVERRIDE" => "letting the game go on after its end".into(),
            "DELAYPERFLAG" => "waiting longer for some civilizations".into(),
            "ADVTEXT" => "changing what an advance is told to do".into(),
            other => other.to_lowercase(),
        }
    };
    let words: Vec<String> = keywords.split(", ").map(word).collect();
    words.join("; ")
}

/// A line of the preflight as the box says it; `None` where nothing differs from the original.
fn plain(gap: &str) -> Option<String> {
    let after = |start: &str| gap.strip_prefix(start);
    // Words that are nothing to the original either.
    if after("Events that never happen, in the original neither").is_some()
        || after("Words in the events that the original passes over too").is_some()
    {
        return None;
    }
    let said = if gap == ENGINE_OPPONENTS {
        "The others are played by ToTEngine's own AI, which does not know the original's plans in the file".into()
    } else if after("Events that never fire because there is no diplomacy yet").is_some() {
        "Events that wait for talks between two civilizations never happen here yet".into()
    } else if let Some(rest) = after("Event actions that do nothing yet: ") {
        format!(
            "Some things its events do are left out here yet: {}",
            in_words(rest)
        )
    } else if after("CHANGETERRAIN on maps other than 0").is_some() {
        "Its events change nothing on the maps that are left out".into()
    } else if after("MAKEAGGRESSION ").is_some() {
        "When an event brings war, some of the original's messages about it are not shown".into()
    } else if after("Event videos are not played").is_some() {
        "The films of its events are not shown".into()
    } else if after("ENDGAME ends the game").is_some() {
        "When an event ends the game you see ToTEngine's own last screen, not the original's".into()
    } else if let Some(rest) =
        after("Starts a fresh engine turn: every unit gets its full movement again")
    {
        format!("The first turn begins anew: every unit has its full movement{rest}")
    } else if after("Diplomacy, spaceflight and other unbuilt").is_some() {
        "Talks, the computers' spaceships and some other parts of the game are simpler than in the original".into()
    } else if after("For the file's player: starts from saved map").is_some() {
        "The file's own player begins with the map as they knew it; what is seen later follows ToTEngine".into()
    } else if after("Uses the legacy engine view on load").is_some() {
        "What the file's own player knows of the map at the start can differ a little".into()
    } else {
        gap.into()
    };
    Some(said)
}

/// A line that a player must know before beginning: what of the scenario is missing or drawn, what follows by itself,
/// in which order to take the cities.
fn known_first(gap: &str) -> bool {
    let begins = [
        "Take the cities in the order",
        "Each of the first five parts has an aim",
        "The events of a new game are drawn by lot",
        "A new game begins from one of ",
        "The author changes its",
        "Its author made an Events file",
        "Cannot be played as it was meant",
        "The scenario sets no last turn",
        "Events.txt is present but could not be read",
        "Resumes the saved turn only",
    ];
    begins.iter().any(|b| gap.starts_with(b))
        || gap.starts_with("Only the first of ") && !gap.ends_with("nobody lives on the others")
        || gap.ends_with("missing from the Rules and cannot move")
}

fn counted(n: usize, one: &str, more: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { more })
}

/// As many of `parts` as there is room for, the first ones first.
fn that_fit(head: &str, parts: &[String], size: u32, room: f64) -> String {
    let mut out = head.to_string();
    for (i, part) in parts.iter().enumerate() {
        let next = format!("{out}{}{part}", if i == 0 { ": " } else { ", " });
        if style::letters_width(&format!("{next} …"), size) * 1.06 > room {
            return format!("{out} …");
        }
        out = next;
    }
    out
}

/// Where the parts of the first page stand; they are laid out from below, and the author's words have the rest.
struct Front {
    civs: f64,
    notes: Vec<String>,
    notes_at: (f64, f64),
    /// So many lines of the author's words, and whether that is not all.
    shown: usize,
    more: bool,
}

impl ScenarioChoice {
    fn rows(&self) -> f64 {
        self.preflight.civs.len().div_ceil(4) as f64
    }

    /// Whether there is anything on the page of options.
    fn has_options(&self) -> bool {
        let chosen = self.maps > 1 || self.starts > 1 || self.lots > 1;
        chosen || self.offers_original() || !self.levels.is_empty() || !self.totpp.is_empty()
    }

    #[cfg(test)]
    pub(super) fn options_for_tests(&self) -> bool {
        self.has_options()
    }

    /// The options in short: what is chosen, and first what is not as the box opens.
    fn options_said(&self, room: f64) -> String {
        let mut parts = Vec::new();
        if let Some(level) = self.levels.get(self.level) {
            parts.push(format!("author's: {level}"));
        }
        for (what, chosen) in [("start", self.start), ("events", self.lot)] {
            parts.extend(chosen.map(|n| format!("{what} {}", n + 1)));
        }
        if self.maps > 1 {
            parts.push(match self.all_maps {
                true => format!("all {} maps", self.maps),
                false => "the first map only".into(),
            });
        }
        if !self.totpp.is_empty() {
            let place = if self.totpp_rules { parts.len() } else { 0 };
            let mode = if self.totpp_rules { "on" } else { "off" };
            parts.insert(place, format!("ToTPP rules {mode}"));
        }
        // Who plays against one is said first.
        if self.offers_original() {
            let who = match self.one_for_all() {
                Some(AiPolicy::OriginalUnits1) => "opponents the original's AI",
                Some(AiPolicy::BuiltIn1 | AiPolicy::AiV1) => "opponents built-in",
                Some(bot) => &format!("opponents {}", watch::bot_name(bot)),
                None => "opponents each its own AI",
            };
            parts.insert(0, who.into());
        }
        that_fit("Options", &parts, style::TYPE_SMALL, room)
    }

    /// A start file in words: the side its author chose in it, and the file.
    fn start_words(&self, n: usize) -> String {
        let Some(start) = self.files.get(n) else {
            return String::new();
        };
        let folder = self.files[0].path.rsplit_once('/').map_or("", |p| p.0);
        let file = start.path.strip_prefix(folder).unwrap_or(&start.path);
        let file = file.trim_start_matches('/');
        let file = file.rsplit_once('.').map_or(file, |f| f.0);
        let words = match start.side.as_str() {
            "" => file.to_string(),
            side => format!("{side} ({file})"),
        };
        saves::fit(&words, style::TYPE_BODY, ROOM - 40.)
    }

    /// The levels in the words of the status line, where they are not the author's.
    pub(super) fn chosen_levels(&self) -> String {
        self.difficulty.chosen_said() + &self.barbarians.chosen_said()
    }

    /// The lines beside "You play", one under the other.
    fn level_buttons(&self) -> Vec<(String, Action)> {
        let lines = [
            (self.difficulty.button(), Action::NextDifficulty),
            (self.barbarians.button(), Action::NextBarbarians),
        ];
        let lines = lines.into_iter();
        lines.filter_map(|(l, a)| Some((l?, a))).collect()
    }

    /// Where the lines above the civs begin.
    fn above_the_civs(&self, civs: f64) -> f64 {
        civs - 30. - LEVEL_STEP * self.level_buttons().len().saturating_sub(1) as f64
    }

    /// Left and width of the box.
    pub(super) fn across(&self) -> (f64, f64) {
        let wider = if self.picture.is_some() { WIDER } else { 0. };
        (180. - wider, 664. + 2. * wider)
    }

    /// Where the words and the buttons begin.
    fn left(&self) -> f64 {
        self.across().0 + 32.
    }

    fn picture_x(&self) -> f64 {
        self.left() + ROOM + 16.
    }

    /// A line of the preflight as it is once the person has chosen: what they chose is not drawn by lot.
    fn said(&self, gap: &str) -> Option<String> {
        let drawn = [
            (
                "A new game begins from one of ",
                self.start,
                self.starts,
                "It begins from",
            ),
            (
                "The events of a new game are drawn by lot",
                self.lot,
                self.lots,
                "Its events come from",
            ),
        ];
        for (line, chosen, of, what) in drawn {
            if let Some(n) = chosen.filter(|_| gap.starts_with(line)) {
                return Some(format!(
                    "{what} file {} of {of}, as you have chosen; the original draws one by lot",
                    n + 1
                ));
            }
        }
        plain(gap)
    }

    /// Why the original's AI cannot play against this seat.
    fn refusal(&self) -> Option<String> {
        let why = self.refused.get(self.civ)?.as_ref()?;
        Some(format!(
            "ToTEngine's own AI plays the others: the original's cannot play here, for {why}."
        ))
    }

    /// Why nobody can choose who plays whom here; none where one can.
    fn no_seats(&self) -> Option<String> {
        if self.offers_original() {
            return None;
        }
        let why = self.refused.get(self.civ).cloned().flatten();
        let why = why.map_or(String::new(), |why| format!(", for {why}"));
        Some(format!(
            "Who plays whom cannot be chosen: only ToTEngine's own AI can play against you here{why}."
        ))
    }

    /// What a player must know before beginning, in lines of the width `room`.
    fn notes(&self, replaces: bool, room: f64) -> Vec<String> {
        let mut notes = Vec::new();
        if replaces {
            notes.push("Starting replaces the running game; save it first to keep it.".into());
        }
        if !self.winnable {
            // An author's own ways to win are events that end the game.
            let ends = |g: &String| g.starts_with("ENDGAME ends the game");
            notes.push(match self.preflight.gaps.iter().any(ends) {
                true => {
                    "No objectives are counted: only an event of its author's can end it early."
                        .into()
                }
                false => "No objectives: nobody can win.".into(),
            });
        }
        // Said at once to whoever would have the original's.
        let wanted = self.wants == AiPolicy::OriginalUnits1;
        notes.extend(self.refusal().filter(|_| wanted));
        if self.offers_original() && self.one_for_all().is_none() {
            notes.push(seats::said(&self.against(), &self.others()) + ".");
        }
        let known = self.preflight.gaps.iter().filter(|g| known_first(g));
        notes.extend(known.filter_map(|g| self.said(g)));
        let lines = |n: &String| plain_wrap(n, style::TYPE_SMALL, room);
        notes.iter().flat_map(lines).collect()
    }

    /// All that differs from the original, those lines among it.
    fn different(&self) -> Vec<String> {
        let mut out = Vec::new();
        if !self.totpp.is_empty() && !self.totpp_rules {
            let left = self.totpp.join(", ");
            out.push(format!(
                "Left out by your choice, though the scenario asks ToTPP for it: {left}"
            ));
        }
        let original = self.against().has_the_originals();
        for gap in &self.preflight.gaps {
            if gap.starts_with("Its author made it to be played as") {
                continue;
            }
            if original && gap == ENGINE_OPPONENTS {
                out.push(
                    "The original's AI plays from the plans in the file; it seeks no alliances and \
                     trades no advances with you yet"
                        .into(),
                );
            } else {
                out.extend(self.said(gap));
            }
        }
        out.extend(self.refusal());
        out.extend(self.difficulty.meant_said());
        if self.offers_original() && self.all_maps {
            out.push(
                "Nobody has compared yet how the original's AI plays on several maps with the original itself"
                    .into(),
            );
        }
        out
    }

    /// Those lines on their screens.
    fn different_pages(&self) -> Vec<Vec<String>> {
        let line = |what: &String| {
            let lines = plain_wrap(what, style::TYPE_SMALL, ROOM - 16.).into_iter();
            let mark = |(i, l): (usize, String)| match i {
                0 => format!("• {l}"),
                _ => format!("   {l}"),
            };
            lines.enumerate().map(mark).collect::<Vec<_>>()
        };
        let lines: Vec<String> = self.different().iter().flat_map(line).collect();
        let most = ((FOOT - TOP - 34.) / SMALL) as usize;
        lines.chunks(most).map(<[String]>::to_vec).collect()
    }

    fn words_pages(&self) -> Vec<Vec<Line>> {
        let most = ((FOOT - TOP + 10.) / WORDS) as usize;
        let lines = author_lines(&self.intro, ROOM);
        lines.chunks(most).map(<[Line]>::to_vec).collect()
    }

    /// The ReadMe files on their screens, each with the title of its file.
    fn manual_pages(&self) -> &[Screen] {
        self.manual_read.get_or_init(|| {
            let most = ((FOOT - TOP + 10.) / WORDS) as usize;
            let mut out = Vec::new();
            for (n, (name, mut lines)) in manual_lines(&self.manual, ROOM).into_iter().enumerate() {
                if n == 0 {
                    // ReadMes begin with copying, patching and batch files.
                    let hint =
                        "(Of what it asks to copy, install or run, ToTEngine needs nothing.)";
                    lines.splice(0..0, [(hint.into(), false), (String::new(), false)]);
                }
                let parts = lines.chunks(most);
                out.extend(parts.map(|part| (name.clone(), part.to_vec())));
            }
            out
        })
    }

    /// Where the next file begins, from the screen `n` on.
    fn next_file(&self, n: usize) -> Option<usize> {
        let pages = self.manual_pages();
        let name = &pages.get(n)?.0;
        (n + 1..pages.len()).find(|&k| pages[k].0 != *name)
    }

    /// The screens of the page that is open, and the one it is at.
    fn screens(&self) -> (usize, usize) {
        match self.page {
            Page::Words(n) => (n, self.words_pages().len()),
            Page::Manual(n) => (n, self.manual_pages().len()),
            Page::Different(n) => (n, self.different_pages().len()),
            Page::Starts(n) => (n, self.files.len().div_ceil(STARTS)),
            Page::Knowers(n) => (n, self.knowers().len()),
            Page::Plan(who, n) => (n, self.plan_pages(who).len()),
            Page::Front | Page::Options | Page::Leader | Page::Picture => (0, 1),
        }
    }

    /// The page after this one: the next screen, then the first page again.
    pub(super) fn next_page(&self) -> Page {
        let (n, all) = self.screens();
        match self.page {
            Page::Words(_) if n + 1 < all => Page::Words(n + 1),
            Page::Manual(_) if n + 1 < all => Page::Manual(n + 1),
            Page::Different(_) if n + 1 < all => Page::Different(n + 1),
            Page::Starts(_) if n + 1 < all => Page::Starts(n + 1),
            Page::Knowers(_) if n + 1 < all => Page::Knowers(n + 1),
            Page::Plan(who, _) if n + 1 < all => Page::Plan(who, n + 1),
            Page::Plan(who, _) => Page::Knowers(who),
            _ => Page::Front,
        }
    }

    pub(super) fn knowers(&self) -> Vec<&'static crate::programs::Program> {
        crate::programs::about(&self.path)
    }

    fn plan_pages(&self, who: usize) -> Vec<Vec<String>> {
        let text = (self.knowers().get(who)).map_or_else(String::new, |p| p.plan_text());
        let mut lines: Vec<String> = Vec::new();
        // The documents break their lines where it suits them: a paragraph is one until an empty line or a new point.
        let mut whole = String::new();
        let end = |whole: &mut String, lines: &mut Vec<String>| {
            if !whole.is_empty() {
                lines.extend(plain_wrap(whole, style::TYPE_SMALL, ROOM));
                whole.clear();
            }
        };
        for line in text.lines() {
            let words = line.trim();
            let point = words.starts_with(['-', '#', '|'])
                || words
                    .split_once(". ")
                    .is_some_and(|w| w.0.parse::<u8>().is_ok());
            if words.is_empty() || point {
                end(&mut whole, &mut lines);
            }
            if words.is_empty() {
                lines.push(String::new());
                continue;
            }
            if !whole.is_empty() {
                whole.push(' ');
            }
            whole.push_str(words.trim_start_matches('#').trim_start());
        }
        end(&mut whole, &mut lines);
        let most = ((FOOT - TOP + 6.) / SMALL) as usize;
        lines.chunks(most).map(<[String]>::to_vec).collect()
    }

    /// The lines about the program that knows the side chosen, and how much room they take with their button.
    fn companion_said(&self) -> (Vec<String>, f64) {
        let Some(program) = self.program() else {
            // Of another side that has one nobody would hear otherwise.
            let sides: Vec<&str> = (self.preflight.civs.iter())
                .filter(|c| self.known_by_a_program(c.civ))
                .map(|c| c.name.trim())
                .collect();
            let said = match (sides.is_empty(), self.knowers().is_empty()) {
                (true, true) => return (Vec::new(), 0.),
                (true, false) => {
                    "A program has played this scenario. Its plan can be read.".to_string()
                }
                (false, _) => format!(
                    "♦ A program knows the {} and can play that side with you: choose it above.",
                    sides.join(" and the ")
                ),
            };
            // The button to those who know it stands at their right.
            let lines = plain_wrap(&said, style::TYPE_SMALL, ROOM - 226.);
            let room = (lines.len() as f64 * SMALL).max(30.) + 4.;
            return (lines, room);
        };
        let mut said = program.record(crate::seat::own_commit());
        if self.companion && self.one_for_all() != Some(AiPolicy::OriginalUnits1) {
            said.push("Your opponents are others than in those games: see Options.".into());
        }
        let lines = plain_wrap(&said.join(" "), style::TYPE_SMALL, ROOM);
        let room = 34. + lines.len() as f64 * SMALL + 4.;
        (lines, room)
    }

    fn known_by_a_program(&self, civ: u8) -> bool {
        crate::programs::knows(&self.path).any(|p| p.civ == civ)
    }

    /// Where the line about the side chosen stands, under the civs.
    fn under_the_civs(&self) -> f64 {
        528. - self.companion_said().1
    }

    fn front(&self, replaces: bool) -> Front {
        let civs = self.under_the_civs() - 2. - self.rows() * CIV_STEP;
        let beside = f64::from(PICTURE_ROOM.0);
        let room = if self.picture.is_some() { beside } else { ROOM };
        let mut notes = self.notes(replaces, room);
        if notes.len() > MOST_NOTES {
            notes.truncate(MOST_NOTES - 1);
            notes.push("More: What is different here.".into());
        }
        let top = self.above_the_civs(civs);
        let above = top - notes.len() as f64 * SMALL;
        // Under the picture where there is one, and then the author's words have their room.
        let (notes_at, end) = match &self.picture {
            Some(picture) => ((self.picture_x(), 118. + picture.height() + 40.), top),
            None => ((self.left(), above), above),
        };
        let lines = author_lines(&self.intro, ROOM).len();
        let room = ((end - 6. - TOP) / WORDS).max(0.) as usize;
        let more = lines > room;
        Front {
            civs,
            notes,
            notes_at,
            shown: if more { room.saturating_sub(1) } else { lines },
            more,
        }
    }
}

/// The introduction of the scenario `path`, whose file is `sav`, with its dates in the words of its labels; and those dates.
pub(super) fn introduction(
    home: &Path,
    path: &str,
    sav: &tot_kit::SaveFile,
    labels: Option<&tot_kit::Labels>,
) -> Introduction {
    let world = engine::boot(sav, 0);
    let date = |d: Option<(i32, _)>| {
        d.map_or_else(String::new, |(n, style)| {
            engine::calendar::date_text(n, style, labels)
        })
    };
    let stem = path.rsplit('/').next().unwrap_or(path);
    let stem = stem.rsplit_once('.').map_or(stem, |(stem, _)| stem);
    let name = sav.scenario_name.as_deref().unwrap_or(stem);
    let (from, to) = (date(world.date()), date(world.briefing_end()));
    let mut found = intro::beside(home, path, [name, &from, &to]).unwrap_or_default();
    if found.title.is_empty() {
        found.title = name.into();
    }
    found
}

fn centred_x(left: f64, line: &str, size: u32) -> f64 {
    left + ((ROOM - style::letters_width(line, size)) / 2.).max(0.)
}

fn draw_lines(lines: &[Line], left: f64, y: f64, draws: &mut Vec<Draw>) {
    for (i, (line, centred)) in lines.iter().enumerate() {
        if line.is_empty() {
            continue;
        }
        let size = style::TYPE_BODY;
        let x = if *centred {
            centred_x(left, line, size)
        } else {
            left
        };
        draws.push(text(x, y + i as f64 * WORDS, line, size, style::TEXT));
    }
}

impl Client {
    /// A picture by its name, for the clients: of the game's sheets, or the title picture of the box that is open.
    pub(super) fn picture(&self, name: &str) -> Option<std::borrow::Cow<'_, atlas::Sprite>> {
        if name.starts_with("overview-") {
            return self.overview_picture(name);
        }
        if !name.starts_with(TITLE) {
            return self.atlas()?.picture(name);
        }
        if let Some(picture) = self.start_picture(name) {
            return Some(std::borrow::Cow::Owned(picture));
        }
        let choice = match &self.modal {
            Some(Modal::ScenarioStart(choice)) => choice,
            Some(Modal::ShipView(view)) => {
                return view.picture(name).map(std::borrow::Cow::Borrowed);
            }
            _ => return None,
        };
        let picture = choice.picture.as_ref()?;
        let which = picture.names.iter().position(|n| n == name)?;
        Some(std::borrow::Cow::Borrowed(&picture.sprites[which]))
    }

    /// Shows a page of the start box; the button that goes on has the focus.
    pub(super) fn start_box_page(&mut self, page: Page) {
        if let Some(Modal::ScenarioStart(choice)) = &mut self.modal {
            choice.page = page;
            self.focus_the_answer();
        }
    }

    pub(super) fn focus_the_answer(&mut self) {
        let buttons = self.buttons();
        let answer = (buttons.iter()).position(|b| matches!(b.action, Action::Accept));
        self.focus_button = answer.unwrap_or(0);
    }

    /// Whether the frame stands on the button that begins. A side with a program or a leader has buttons that another has not:
    /// the frame stays with its button then, not with its number.
    pub(super) fn holds_the_answer(&self) -> bool {
        let buttons = self.buttons();
        let held = buttons.get(self.focus_button);
        held.is_some_and(|b| matches!(b.action, Action::Accept))
    }

    pub(super) fn start_box_buttons(&self, choice: &ScenarioChoice) -> Vec<Button> {
        let mut b = Vec::new();
        let mut add = |x: f64, y: f64, w: f64, h: f64, label: String, action: Action| {
            b.push(Button {
                x,
                y,
                w,
                h,
                label,
                action,
            });
        };
        let page = |p| Action::StartPage(p);
        let left = choice.left();
        if let Some(picture) = (choice.picture.as_ref()).filter(|_| choice.page != Page::Picture) {
            let y = 118. + picture.height() + 6.;
            let x = choice.picture_x() + f64::from(PICTURE_ROOM.0) - 90.;
            add(x, y, 90., 24., "Larger".into(), page(Page::Picture));
        }
        match choice.page {
            Page::Front => {
                let front = choice.front(self.loaded.is_some());
                if let Some(at) = choice.files.iter().position(|s| s.path == choice.path) {
                    let label = format!("Start {} of {}: change", at + 1, choice.files.len());
                    add(
                        left + ROOM - 180.,
                        146.,
                        180.,
                        24.,
                        label,
                        page(Page::Starts(0)),
                    );
                }
                if front.more {
                    let y = TOP + front.shown as f64 * WORDS - 1.;
                    let label = "… more".into();
                    add(left + ROOM - 90., y, 90., 24., label, page(Page::Words(0)));
                }
                let top = choice.above_the_civs(front.civs) - 1.;
                if let Some(label) = choice.leader.button(choice.civ, 198.) {
                    add(left, front.civs - 31., 214., 26., label, Action::OpenLeader);
                }
                for (i, (label, action)) in choice.level_buttons().into_iter().enumerate() {
                    let (wide, y) = (376., top + i as f64 * LEVEL_STEP);
                    add(left + ROOM - wide, y, wide, 26., label, action);
                }
                for (i, c) in choice.preflight.civs.iter().enumerate() {
                    let (col, row) = (i % 4, i / 4);
                    add(
                        left + col as f64 * 152.,
                        front.civs + row as f64 * CIV_STEP,
                        144.,
                        30.,
                        format!(
                            "{} {}{}",
                            if i == choice.civ { "●" } else { "○" },
                            c.name,
                            if choice.known_by_a_program(c.civ) {
                                " ♦"
                            } else {
                                ""
                            }
                        ),
                        Action::ScenarioCiv(i),
                    );
                }
                if let Some(program) = choice.program() {
                    let with = match choice.companion {
                        true => &program.name,
                        false => "nobody",
                    };
                    let label = format!("Play with: {with} ▸");
                    let y = choice.under_the_civs() + 20.;
                    add(left, y, 376., 28., label, Action::PlayWith);
                }
                if !choice.knowers().is_empty() {
                    let label = "Who knows this scenario ▸".into();
                    let y = choice.under_the_civs() + 20.;
                    let x = left + ROOM - 216.;
                    add(x, y, 216., 28., label, page(Page::Knowers(0)));
                }
                let reads = !choice.manual.is_empty();
                // The options name the opponents, and need the room for it.
                let (wide, right) = if reads { (276., 172.) } else { (296., 296.) };
                if choice.has_options() {
                    let label = choice.options_said(wide - 16.);
                    add(left, 554., wide, 30., label, page(Page::Options));
                }
                if reads {
                    let action = page(Page::Manual(0));
                    add(
                        left + wide + 8.,
                        554.,
                        ROOM - wide - right - 16.,
                        30.,
                        "Its author's ReadMe".into(),
                        action,
                    );
                }
                let label = format!("What is different here ({})", choice.different().len());
                let action = page(Page::Different(0));
                add(left + ROOM - right, 554., right, 30., label, action);
                add(
                    left,
                    FOOT,
                    200.,
                    FOOT_H,
                    "Begin [Enter]".into(),
                    Action::Accept,
                );
                let watch = match choice.lineup().alike() {
                    Some(bot) => format!("Watch: {} plays every civ", watch::bot_name(bot)),
                    None => "Watch: each civ with its own bot".into(),
                };
                add(
                    left + 210.,
                    FOOT,
                    280.,
                    FOOT_H,
                    watch,
                    Action::WatchScenario,
                );
                add(
                    left + 500.,
                    FOOT,
                    100.,
                    FOOT_H,
                    "Back [Esc]".into(),
                    Action::Cancel,
                );
            }
            Page::Picture => {
                add(
                    left,
                    FOOT,
                    200.,
                    FOOT_H,
                    "Done [Enter]".into(),
                    Action::Accept,
                );
            }
            Page::Leader => {
                for (i, (label, woman)) in choice
                    .leader
                    .sex_buttons(choice.civ)
                    .into_iter()
                    .enumerate()
                {
                    let x = left + 154. * i as f64;
                    add(x, 300., 144., 30., label, Action::LeaderSex(woman));
                }
                add(
                    left,
                    FOOT,
                    200.,
                    FOOT_H,
                    "Done [Enter]".into(),
                    Action::Accept,
                );
                let back = "Back [Esc]".into();
                add(left + 480., FOOT, 120., FOOT_H, back, Action::Cancel);
            }
            Page::Options => {
                for (i, (label, _, action)) in self.start_options(choice).into_iter().enumerate() {
                    add(left, 176. + i as f64 * 64., 270., 34., label, action);
                }
                add(
                    left,
                    FOOT,
                    200.,
                    FOOT_H,
                    "Done [Enter]".into(),
                    Action::Accept,
                );
            }
            Page::Words(n)
            | Page::Manual(n)
            | Page::Different(n)
            | Page::Starts(n)
            | Page::Knowers(n)
            | Page::Plan(_, n) => {
                let who = choice.knowers().get(n).copied();
                if let Some(p) = who.filter(|_| matches!(choice.page, Page::Knowers(_))) {
                    let mut x = left;
                    let mut row = |label: &str, action| {
                        add(x, FOOT - 48., 190., 32., label.into(), action);
                        x += 205.;
                    };
                    if p.plays_with_me() {
                        row("Play with it", Action::Knower(n, Knower::Play));
                        row("Watch it play", Action::Knower(n, Knower::Watch));
                    }
                    row("Read its plan", page(Page::Plan(n, 0)));
                }
                if let Page::Starts(n) = choice.page {
                    let rows = choice
                        .files
                        .iter()
                        .enumerate()
                        .skip(n * STARTS)
                        .take(STARTS);
                    for (i, start) in rows {
                        let mark = match start.path == choice.path {
                            true => "●",
                            false => "○",
                        };
                        let label = format!("{mark} {}", choice.start_words(i));
                        let y = TOP + (i % STARTS) as f64 * CIV_STEP;
                        let go = Action::Gallery(gallery::Go::Start(start.path.clone()));
                        add(left, y, ROOM, 30., label, go);
                    }
                }
                let (at, all) = choice.screens();
                let last = at + 1 >= all;
                let label = if last { "Done [Enter]" } else { "Next [Enter]" };
                add(left, FOOT, 200., FOOT_H, label.into(), Action::Accept);
                if let Some(before) = n.checked_sub(1) {
                    let before = match choice.page {
                        Page::Words(_) => Page::Words(before),
                        Page::Manual(_) => Page::Manual(before),
                        Page::Starts(_) => Page::Starts(before),
                        Page::Knowers(_) => Page::Knowers(before),
                        Page::Plan(who, _) => Page::Plan(who, before),
                        _ => Page::Different(before),
                    };
                    add(
                        left + 210.,
                        FOOT,
                        130.,
                        FOOT_H,
                        "Previous".into(),
                        page(before),
                    );
                }
                let other = matches!(choice.page, Page::Manual(_));
                if let Some(other) = choice.next_file(n).filter(|_| other) {
                    let (x, action) = (left + 345., page(Page::Manual(other)));
                    add(x, FOOT, 130., FOOT_H, "Next file".into(), action);
                }
                add(
                    left + 480.,
                    FOOT,
                    120.,
                    FOOT_H,
                    "Back [Esc]".into(),
                    Action::Cancel,
                );
            }
        }
        b
    }

    /// The options that this scenario has: what the button says, what it means, and what it does.
    fn start_options(&self, choice: &ScenarioChoice) -> Vec<(String, String, Action)> {
        let mut out = Vec::new();
        if let Some(level) = choice.levels.get(choice.level) {
            out.push((
                format!("Its author's level: {level} ▸"),
                "How hard its author made it: which of the author's own files it uses. It leaves the difficulty below as it is.".into(),
                Action::AuthorLevel,
            ));
            if let Some(d) = choice.difficulty.now() {
                out.push((
                    format!("Difficulty: {d} ▸"),
                    "The game's own level, as on the first page: content citizens, food, barbarians. It changes no file of the author's.".into(),
                    Action::NextDifficulty,
                ));
            }
        }
        let lots = [
            (
                "Start",
                choice.starts,
                choice.start,
                "The file the game begins from: drawn as in the original, or one that you choose.",
                Action::NextStart,
            ),
            (
                "Events",
                choice.lots,
                choice.lot,
                "Which of its author's files of events: drawn as in the original, or one that you choose.",
                Action::NextEvents,
            ),
        ];
        for (what, of, chosen, why, action) in lots.into_iter().filter(|l| l.1 > 1) {
            let label = match chosen {
                Some(n) => format!("{what}: {} of {of} ▸", n + 1),
                None => format!("{what}: by lot ▸"),
            };
            out.push((label, why.into(), action));
        }
        if !choice.totpp.is_empty() {
            let mode = if choice.totpp_rules { "on" } else { "off" };
            out.push((
                format!("ToTPP rules: {mode}"),
                "The scenario asks for rules of ToTPP, a later addition to the game. Off plays without them.".into(),
                Action::TotppRules,
            ));
        }
        if choice.maps > 1 {
            let label = match choice.all_maps {
                true => format!("Maps: all {}", choice.maps),
                false => format!("Maps: only the first of {}", choice.maps),
            };
            let why = "On all of them, or on the first alone, where units and cities of the others are left out.";
            out.push((label, why.into(), Action::AllMaps));
        }
        if choice.offers_original() {
            let label = match choice.one_for_all() {
                Some(bot) => setup::opponents_label(bot),
                None => "Opponents: each its own AI".into(),
            };
            let why = "The original's AI negotiates, sends emissaries and may see the whole map, as in the original. ToTEngine's own sends nobody.";
            out.push((label, why.into(), Action::Opponents));
            let open = Action::Seats(seats::Choice::Open);
            let why =
                "Another computer player for single civilizations, in the game you play or watch.";
            out.push(("Who plays whom…".into(), why.into(), open));
        }
        out
    }

    pub(super) fn start_box_draws(&self, choice: &ScenarioChoice, draws: &mut Vec<Draw>) {
        let left = choice.left();
        let head = |title: &str, draws: &mut Vec<Draw>| {
            let sizes = [style::TYPE_DISPLAY, style::TYPE_TITLE, style::TYPE_BODY];
            let fits = |&s: &u32| style::letters_width(title, s) * 1.06 <= ROOM;
            let size = sizes.into_iter().find(fits).unwrap_or(style::TYPE_SMALL);
            let title = plain_wrap(title, size, ROOM).swap_remove(0);
            draws.push(text(left, 118., &title, size, style::TEXT_BRIGHT));
        };
        let small = |y: f64, line: &str, color: &str, draws: &mut Vec<Draw>| {
            draws.push(text(left, y, line, style::TYPE_SMALL, color));
        };
        let (at, screens) = choice.screens();
        let paged = |title: String| match screens {
            0 | 1 => title,
            _ => format!("{title}, page {} of {screens}", at + 1),
        };
        let p = &choice.preflight;
        if let Some(picture) = &choice.picture {
            draws.push(match choice.page {
                Page::Picture => picture.draw(1, (left, 118.), PICTURE_LARGE),
                _ => picture.draw(0, (choice.picture_x(), 118.), PICTURE_ROOM),
            });
        }
        match choice.page {
            Page::Picture => {}
            Page::Front => {
                let front = choice.front(self.loaded.is_some());
                head(&choice.title, draws);
                // Many authors tell the dates themselves.
                let told = |d: &&String| !choice.intro.iter().any(|p| p.text.contains(d.as_str()));
                let mut about: Vec<String> = choice.date.iter().filter(told).cloned().collect();
                about.push(counted(p.civs.len(), "civilization", "civilizations"));
                if choice.maps > 1 && choice.all_maps {
                    about.push(format!("{} maps", choice.maps));
                }
                small(150., &about.join(" · "), style::TEXT_DIM, draws);
                let lines = author_lines(&choice.intro, ROOM);
                draw_lines(&lines[..front.shown.min(lines.len())], left, TOP, draws);
                if lines.is_empty() {
                    small(
                        TOP + 2.,
                        "Its author wrote no introduction.",
                        style::TEXT_DIM,
                        draws,
                    );
                }
                for (i, note) in front.notes.iter().enumerate() {
                    let (x, y) = front.notes_at;
                    let y = y + i as f64 * SMALL;
                    draws.push(text(x, y, note, style::TYPE_SMALL, style::WARN));
                }
                // Above whom one is, where a leader is chosen.
                let y = choice.above_the_civs(front.civs) + 6.;
                draws.push(text(
                    left,
                    y,
                    "You play",
                    style::TYPE_BODY,
                    style::TEXT_BRIGHT,
                ));
                let Some(civ) = p.civs.get(choice.civ) else {
                    return;
                };
                let mut has = vec![format!(
                    "{}, {}",
                    counted(civ.units, "unit", "units"),
                    counted(civ.cities, "city", "cities")
                )];
                has.push(if choice.meant.iter().any(|m| m == civ.name.trim()) {
                    "its author made it for this side".into()
                } else if !choice.meant.is_empty() {
                    let meant = choice.meant.join(", ");
                    format!("its author made it to be played as: {meant}")
                } else if civ.human_in_file {
                    "the side chosen in the file".into()
                } else {
                    String::new()
                });
                let events = choice.events.get(choice.level);
                has.extend(events.and_then(|e| e.get(choice.civ)).cloned().flatten());
                has.retain(|w| !w.is_empty());
                let line = plain_wrap(&has.join(" · "), style::TYPE_SMALL, ROOM).swap_remove(0);
                let y = choice.under_the_civs();
                small(y, &line, style::TEXT, draws);
                for (i, line) in choice.companion_said().0.iter().enumerate() {
                    let below = if choice.program().is_some() { 52. } else { 20. };
                    let y = y + below + i as f64 * SMALL;
                    small(y, line, style::TEXT_DIM, draws);
                }
            }
            Page::Words(_) => {
                head(&paged(choice.title.clone()), draws);
                let pages = choice.words_pages();
                draw_lines(pages.get(at).map_or(&[], Vec::as_slice), left, 156., draws);
            }
            Page::Manual(_) => {
                if let Some((name, lines)) = choice.manual_pages().get(at) {
                    head(&paged(name.clone()), draws);
                    draw_lines(lines, left, 156., draws);
                }
            }
            Page::Leader => {
                let (asks, called) = choice.leader.words(choice.civ, &self.entry);
                head(&asks, draws);
                small(150., &choice.title, style::TEXT_DIM, draws);
                let y = 196.;
                small(
                    y,
                    "Leave it empty for the author's.",
                    style::TEXT_DIM,
                    draws,
                );
                draws.push(text(
                    left,
                    356.,
                    &called,
                    style::TYPE_TITLE,
                    style::TEXT_BRIGHT,
                ));
            }
            Page::Options => {
                head("Options", draws);
                small(150., &choice.title, style::TEXT_DIM, draws);
                let options = self.start_options(choice);
                if let Some(why) = choice.no_seats() {
                    let y = 176. + options.len() as f64 * 64.;
                    let lines = plain_wrap(&why, style::TYPE_SMALL, ROOM);
                    for (n, line) in lines.iter().enumerate() {
                        small(y + n as f64 * SMALL, line, style::TEXT_DIM, draws);
                    }
                }
                for (i, (_, why, _)) in options.iter().enumerate() {
                    let lines = plain_wrap(why, style::TYPE_SMALL, 310.);
                    for (n, line) in lines.iter().enumerate() {
                        let y = 176. + i as f64 * 64. + n as f64 * SMALL;
                        let size = style::TYPE_SMALL;
                        draws.push(text(left + 286., y, line, size, style::TEXT));
                    }
                }
            }
            Page::Starts(_) => {
                head(&paged("From where it begins".into()), draws);
                small(150., &choice.title, style::TEXT_DIM, draws);
            }
            Page::Knowers(n) => {
                head(&paged("Who knows this scenario".into()), draws);
                small(150., &choice.title, style::TEXT_DIM, draws);
                let Some(who) = choice.knowers().get(n).copied() else {
                    return;
                };
                let mut letters = who.name.chars();
                let first = letters.next().into_iter().flat_map(char::to_uppercase);
                let name: String = first.chain(letters).collect();
                draws.push(text(
                    left,
                    TOP + 4.,
                    &name,
                    style::TYPE_TITLE,
                    style::TEXT_BRIGHT,
                ));
                let mut said = vec![format!("It plays the {}.", who.side)];
                said.extend(who.record(crate::seat::own_commit()));
                said.extend(who.older_records());
                said.extend(Some(who.note.clone()).filter(|n| !n.is_empty()));
                said.push(match who.plays_with_me() {
                    true => "It can sit beside you and propose its orders, or play alone while you look on: any key or click stops it, and then it asks you.".into(),
                    false => "It cannot sit beside you yet. Its plan can be read.".into(),
                });
                let mut y = TOP + 36.;
                for part in &said {
                    for line in plain_wrap(part, style::TYPE_SMALL, ROOM) {
                        small(y, &line, style::TEXT, draws);
                        y += SMALL;
                    }
                    y += 6.;
                }
            }
            Page::Plan(who, _) => {
                let name = choice.knowers().get(who).map_or("", |p| p.name.as_str());
                head(&paged(format!("The plan of {name}")), draws);
                small(150., &choice.title, style::TEXT_DIM, draws);
                let pages = choice.plan_pages(who);
                for (i, line) in pages.get(at).into_iter().flatten().enumerate() {
                    small(TOP + i as f64 * SMALL, line, style::TEXT, draws);
                }
            }
            Page::Different(_) => {
                head(&paged("What is different here".into()), draws);
                small(150., &choice.path, style::TEXT_DIM, draws);
                let size = format!(
                    "Turn {} · map {} × {} · opponents: {}",
                    p.turn,
                    p.width * 2,
                    p.height,
                    choice.against()
                );
                small(150. + SMALL, &size, style::TEXT_DIM, draws);
                let pages = choice.different_pages();
                for (i, line) in pages.get(at).into_iter().flatten().enumerate() {
                    let y = TOP + 22. + i as f64 * SMALL;
                    small(y, line, style::TEXT, draws);
                }
            }
        }
    }

    /// The ReadMe files of the scenario that is played.
    pub(super) fn manuals(&self) -> Vec<ReadMe> {
        let loaded = self.loaded.as_ref();
        let loaded = loaded.filter(|l| l.scenario_snapshot.is_some());
        let source = loaded.and_then(|l| l.resources.sources.get("scenario"));
        source.map_or_else(Vec::new, |s| {
            readme::beside(Path::new(self.home.trim()), &s.relative)
        })
    }

    /// Game, Read Me: during the game.
    pub(super) fn read_the_manual(&mut self) -> Result<(), String> {
        let files = manual_lines(&self.manuals(), 500.);
        if files.is_empty() {
            return Err("No ReadMe lies beside this game".into());
        }
        let plain = |(name, lines): (String, Vec<Line>)| {
            (name, lines.into_iter().map(|l| l.0).collect::<Vec<_>>())
        };
        let files: Vec<_> = files.into_iter().map(plain).collect();
        self.open(Modal::Reading(reading::Reading::of_files(&files)));
        Ok(())
    }

    /// Game, About this scenario: its author's words again, during the game.
    pub(super) fn read_about(&mut self) -> Result<(), String> {
        let none = "This game is not a scenario";
        let loaded = self.loaded.as_ref().ok_or(none)?;
        let bytes = loaded.scenario_snapshot.as_ref().ok_or(none)?;
        let path = &loaded.resources.sources.get("scenario").ok_or(none)?;
        let sav = tot_kit::parse_sav(bytes).map_err(|e| e.to_string())?;
        let labels = loaded.resources.labels.as_ref();
        let about = introduction(Path::new(self.home.trim()), &path.relative, &sav, labels);
        let mut lines: Vec<String> = author_lines(&about.text, 500.)
            .into_iter()
            .map(|l| l.0)
            .collect();
        if lines.is_empty() {
            lines.push("Its author wrote no introduction.".into());
        }
        if let Some(at) = self.played_at() {
            let at = plain_wrap(&at, style::TYPE_BODY, 500.);
            lines.splice(0..0, at.into_iter().chain([String::new()]));
        }
        self.open(Modal::Reading(reading::Reading::of_lines(
            &about.title,
            &lines,
        )));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn technical_lines_are_said_in_words_or_not_at_all() {
        let idle = "Words in the events that the original passes over too, misspelt mostly: HASTRIGGERED ×19";
        assert_eq!(plain(idle), None);
        let never = "Events that never happen, in the original neither, for it does not know their trigger: FLAG ×2";
        assert_eq!(plain(never), None);
        let said = plain("Event actions that do nothing yet: DELAYPERFLAG ×6, TRANSPORT").unwrap();
        assert!(said.ends_with(
            "waiting longer for some civilizations; opening or closing ways between the maps"
        ));
        assert_eq!(plain("Something new").as_deref(), Some("Something new"));
        assert!(plain(ENGINE_OPPONENTS)
            .unwrap()
            .contains("ToTEngine's own AI"));
    }

    #[test]
    fn what_must_be_known_first_is_on_the_first_page() {
        for gap in [
            "Take the cities in the order its events name; the parts follow it",
            "The events of a new game are drawn by lot from 9 files, as in the original",
            "A new game begins from one of 5 files by lot, as in the original",
            "Only the first of 2 maps is played: 120 units and 120 cities on the other maps are left out",
        ] {
            assert!(known_first(gap), "{gap}");
        }
        assert!(!known_first(ENGINE_OPPONENTS));
        let empty = "Only the first of 2 maps is played; nobody lives on the others";
        assert!(!known_first(empty));
    }

    #[test]
    fn the_options_are_named_as_far_as_there_is_room() {
        let parts = ["level Base".to_string(), "all 4 maps".into()];
        assert_eq!(
            that_fit("Options", &parts, 13, 280.),
            "Options: level Base, all 4 maps"
        );
        assert_eq!(
            that_fit("Options", &parts, 13, 140.),
            "Options: level Base …"
        );
        assert_eq!(that_fit("Options", &[], 13, 140.), "Options");
    }
}
