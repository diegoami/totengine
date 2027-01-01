//! What an author wrote beside a scenario for its player: the ReadMe. Whom to play, the house rules and how it is won
//! often stand nowhere else, and the original does not show it. Plain texts, web pages, RTF and the documents of old
//! Word are read; of others the player is told the name.
//!
//! The files belong to the installation and are read as strangers' data: with bounds, for their letters alone. A page's
//! scripts, pictures and links are dropped.
use super::contained;
use std::io::Read;
use std::path::{Path, PathBuf};

const MOST_FILES: usize = 12;
const MOST_BYTES: u64 = 32 * 1024 * 1024;
const MOST_LETTERS: usize = 400_000;
/// A line this long was broken for a screen's width, not by its sense.
const FULL_LINE: usize = 60;

const MOST_IN_A_WORD: usize = 44;

/// Manuals that are not named like one, by the start file.
const OTHERWISE_NAMED: [(&str, &str); 1] = [("1967.scn", "six.txt")];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReadMe {
    /// The file as the player knows it.
    pub name: String,
    path: PathBuf,
}

/// What is said of a page that has pictures and no words.
fn pictured(page: &str) -> Option<String> {
    let lower = page.to_ascii_lowercase();
    let mut names: Vec<&str> = Vec::new();
    for (at, _) in lower.match_indices("<img") {
        let tag = &page[at..at + page[at..].find('>')?];
        let Some(source) = lower[at..at + tag.len()].find("src=") else {
            continue;
        };
        let name = tag[source + 4..].trim_start_matches(['"', '\'']);
        let name = name.split(['"', '\'', ' ']).next().unwrap_or("");
        if !name.is_empty() && !names.contains(&name) {
            names.push(name);
        }
    }
    (!names.is_empty()).then(|| {
        let all = names.join(", ");
        format!("This page has no words, only pictures, which are not shown here: {all}")
    })
}

impl ReadMe {
    /// Its paragraphs; an empty one stands between two parts. `None` if it cannot be read here.
    pub fn text(&self) -> Option<Vec<String>> {
        let mut bytes = Vec::new();
        let file = std::fs::File::open(&self.path).ok()?;
        file.take(MOST_BYTES + 1).read_to_end(&mut bytes).ok()?;
        if bytes.len() as u64 > MOST_BYTES {
            return None;
        }
        let paragraphs = match kind(&self.name)? {
            "txt" => joined(&windows_text(&bytes)),
            "htm" | "html" => {
                let text = encoded(&bytes);
                let paragraphs = tidy(&page(&text));
                match paragraphs.iter().any(|p| !p.is_empty()) {
                    true => paragraphs,
                    // It says which picture to look for, for none is shown here.
                    false => pictured(&text).into_iter().collect(),
                }
            }
            "rtf" => tidy(&rtf(&bytes)?),
            "doc" if bytes.starts_with(b"{\\rtf") => tidy(&rtf(&bytes)?),
            // A plain text that is only called so.
            "doc" if !bytes.contains(&0) => joined(&windows_text(&bytes)),
            "doc" => tidy(&word(&bytes)?),
            _ => return None,
        };
        paragraphs
            .iter()
            .any(|p| !p.is_empty())
            .then_some(paragraphs)
    }
}

fn kind(name: &str) -> Option<&'static str> {
    let end = name.rsplit_once('.')?.1.to_ascii_lowercase();
    let known = ["txt", "htm", "html", "rtf", "doc", "docx", "pdf"];
    known.into_iter().find(|k| *k == end)
}

/// Whether an author names a manual so.
fn named_so(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let says = ["read", "notes", "strategy", "manual", "scenario info"];
    says.iter().any(|w| name.contains(w)) && !name.contains("skin")
}

/// The ReadMes of the scenario `relative`: beside it and in a folder of that name; for a start in a folder of starts, those
/// of the folder above.
pub fn beside(home: &Path, relative: &str) -> Vec<ReadMe> {
    let relative = relative.replace('\\', "/");
    let Some((folder, file)) = relative.rsplit_once('/') else {
        return Vec::new();
    };
    let Ok(root) = home.canonicalize() else {
        return Vec::new();
    };
    let own = in_folder(&root, folder, file);
    match folder.rsplit_once('/') {
        Some((above, _)) if own.is_empty() && !above.eq_ignore_ascii_case("scenario") => {
            in_folder(&root, above, file)
        }
        _ => own,
    }
}

pub(super) fn in_folder(root: &Path, folder: &str, start: &str) -> Vec<ReadMe> {
    let entries = |dir: &Path| {
        let mut all: Vec<_> = std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
            .collect();
        // The ReadMe itself comes first.
        all.sort_by_key(|(name, _)| {
            let name = name.to_ascii_lowercase();
            (!name.contains("read"), name)
        });
        all
    };
    let Ok(dir) = contained(root, root.join(folder)) else {
        return Vec::new();
    };
    let (mut files, mut seen) = (Vec::new(), std::collections::HashSet::new());
    let mut take = |name: String, path: &Path| {
        let Ok(path) = contained(root, path.to_path_buf()) else {
            return;
        };
        let read = path.is_file() && kind(&name).is_some() && files.len() < MOST_FILES;
        if read && seen.insert(path.clone()) {
            files.push(ReadMe { name, path });
        }
    };
    let otherwise = OTHERWISE_NAMED
        .iter()
        .find(|(s, _)| s.eq_ignore_ascii_case(start));
    let all = entries(&dir);
    for (name, path) in &all {
        let other = otherwise.is_some_and(|(_, file)| file.eq_ignore_ascii_case(name));
        if other || named_so(name) {
            take(name.clone(), path);
        }
    }
    for (name, path) in &all {
        if name.to_ascii_lowercase().starts_with("read") && path.is_dir() {
            for (inner, path) in entries(path) {
                take(format!("{name}/{inner}"), &path);
            }
        }
    }
    files
}

/// A byte as Windows writes it, with its quotation marks and dashes.
pub(crate) fn windows_letter(byte: u8) -> char {
    // What Windows has between 0x80 and 0x9f; nothing stands for five of them.
    const THERE: [char; 32] = [
        '€', ' ', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', ' ', 'Ž', ' ', ' ', '‘',
        '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', ' ', 'ž', 'Ÿ',
    ];
    match byte {
        0x80..=0x9f => THERE[usize::from(byte - 0x80)],
        b => char::from(b),
    }
}

pub(super) fn windows_text(bytes: &[u8]) -> String {
    bytes.iter().map(|&b| windows_letter(b)).collect()
}

/// A page's letters: as UTF-8 where they are that.
fn encoded(bytes: &[u8]) -> String {
    match std::str::from_utf8(bytes) {
        Ok(text) => text.into(),
        Err(_) => windows_text(bytes),
    }
}

/// One paragraph a line, no more than one empty one in a row, and none at the ends.
fn tidy(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut letters = 0;
    for line in text.lines() {
        // What an author drew with letters, a row of stars or an address, has to fit a line.
        let words = line.split_whitespace().map(|w| {
            let letters: Vec<char> = w.chars().collect();
            let parts = letters.chunks(MOST_IN_A_WORD);
            let parts = parts.map(|p| p.iter().collect::<String>());
            match letters.first() {
                Some(first) if letters.iter().all(|c| c == first) => {
                    parts.take(1).collect::<String>()
                }
                _ => parts.collect::<Vec<_>>().join(" "),
            }
        });
        let line = words.collect::<Vec<_>>().join(" ");
        if line.is_empty() && out.last().is_none_or(String::is_empty) {
            continue;
        }
        letters += line.len();
        if letters > MOST_LETTERS {
            break;
        }
        out.push(line);
    }
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out
}

/// A plain text, whose lines were broken for a screen: a line goes on with the next one if it is full. What begins with
/// a mark, a space or a number begins a line of its own.
fn joined(text: &str) -> Vec<String> {
    let mut out = String::new();
    let mut full = false;
    for line in text.lines() {
        let line = line.trim_end();
        let begins = line
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphabetic() && !"(\"'“‘".contains(c));
        if full && !begins {
            out.push(' ');
        } else {
            out.push('\n');
        }
        out.push_str(line);
        full = line.chars().count() >= FULL_LINE;
    }
    tidy(&out)
}

fn page(html: &str) -> String {
    let (mut out, mut rest) = (String::new(), html);
    let mut kept = false;
    while let Some(at) = rest.find('<') {
        push_words(&mut out, &rest[..at], kept);
        rest = &rest[at..];
        if rest.starts_with("<!--") {
            rest = rest.find("-->").map_or("", |end| &rest[end + 3..]);
            continue;
        }
        let Some(end) = rest.find('>') else {
            return out;
        };
        let tag = rest[1..end].to_ascii_lowercase();
        rest = &rest[end + 1..];
        let name = tag.split(|c: char| c.is_whitespace()).next();
        let name = name.unwrap_or_default().trim_end_matches('/');
        match name {
            "script" | "style" | "title" => {
                let close = format!("</{name}");
                let lower = rest.to_ascii_lowercase();
                let gone = lower
                    .find(&close)
                    .and_then(|at| Some(at + lower[at..].find('>')? + 1));
                rest = gone.map_or("", |at| &rest[at..]);
            }
            "pre" => kept = true,
            "/pre" => kept = false,
            "br" | "tr" | "/tr" | "div" | "/div" | "dt" | "dd" => out.push('\n'),
            "li" => out.push_str("\n• "),
            "td" | "th" => out.push_str("  "),
            "p" | "/p" | "hr" | "table" | "/table" | "ul" | "/ul" | "ol" | "/ol" => {
                out.push_str("\n\n");
            }
            heading if heading.trim_start_matches('/').starts_with('h') && heading.len() < 4 => {
                out.push_str("\n\n");
            }
            _ => {}
        }
    }
    push_words(&mut out, rest, kept);
    out
}

/// Words between two tags, with their entities; the breaks of the file count only where the page keeps them.
fn push_words(out: &mut String, words: &str, kept: bool) {
    let mut rest = words;
    while let Some(at) = rest.find('&') {
        plain(out, &rest[..at], kept);
        rest = &rest[at + 1..];
        let end = rest.char_indices().take(10).find(|(_, c)| *c == ';');
        let known = end.and_then(|(end, _)| Some((entity(&rest[..end])?, end + 1)));
        match known {
            Some((letter, after)) => {
                out.push(letter);
                rest = &rest[after..];
            }
            None => out.push('&'),
        }
    }
    plain(out, rest, kept);
}

fn plain(out: &mut String, words: &str, kept: bool) {
    let broken = |c: char| c == '\n' || c == '\r';
    out.extend(
        words
            .chars()
            .map(|c| if !kept && broken(c) { ' ' } else { c }),
    );
}

fn entity(name: &str) -> Option<char> {
    if let Some(number) = name.strip_prefix('#') {
        let n = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };
        return match u8::try_from(n) {
            Ok(b) => Some(windows_letter(b)),
            Err(_) => char::from_u32(n),
        };
    }
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "nbsp" => ' ',
        "copy" => '©',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "hellip" => '…',
        "ndash" => '–',
        "mdash" => '—',
        "bull" | "middot" => '•',
        "eacute" => 'é',
        "egrave" => 'è',
        "agrave" => 'à',
        "auml" => 'ä',
        "ouml" => 'ö',
        "uuml" => 'ü',
        "szlig" => 'ß',
        _ => return None,
    })
}

/// The letters of an RTF file. Groups that hold no text of the document (fonts, styles, pictures ...) are left out.
fn rtf(bytes: &[u8]) -> Option<String> {
    if !bytes.starts_with(b"{\\rtf") {
        return None;
    }
    const NO_TEXT: [&str; 18] = [
        "fonttbl",
        "colortbl",
        "stylesheet",
        "info",
        "pict",
        "object",
        "header",
        "headerl",
        "headerr",
        "headerf",
        "footer",
        "footerl",
        "footerr",
        "footerf",
        "fldinst",
        "listtable",
        "listoverridetable",
        "themedata",
    ];
    let mut out = String::new();
    // Whether the group is left out, and how many letters stand for one beyond Windows'.
    let mut groups: Vec<(bool, usize)> = Vec::new();
    let mut now = (false, 1);
    let (mut i, mut skip) = (0, 0);
    while i < bytes.len() && out.len() <= MOST_LETTERS {
        let b = bytes[i];
        i += 1;
        let letter = match b {
            b'{' => {
                groups.push(now);
                None
            }
            b'}' => {
                now = groups.pop()?;
                None
            }
            b'\\' => {
                let next = *bytes.get(i)?;
                if !next.is_ascii_alphabetic() {
                    i += 1;
                    match next {
                        b'\'' => {
                            let hex = std::str::from_utf8(bytes.get(i..i + 2)?).ok()?;
                            i += 2;
                            u8::from_str_radix(hex, 16).ok().map(windows_letter)
                        }
                        b'\\' | b'{' | b'}' => Some(char::from(next)),
                        b'~' => Some(' '),
                        b'_' => Some('-'),
                        b'\n' | b'\r' => Some('\n'),
                        b'*' => {
                            now.0 = true;
                            None
                        }
                        _ => None,
                    }
                } else {
                    let from = i;
                    while bytes.get(i).is_some_and(u8::is_ascii_alphabetic) {
                        i += 1;
                    }
                    let word = std::str::from_utf8(&bytes[from..i]).ok()?;
                    let from = i;
                    if bytes.get(i) == Some(&b'-') {
                        i += 1;
                    }
                    while bytes.get(i).is_some_and(u8::is_ascii_digit) {
                        i += 1;
                    }
                    let number: Option<i64> = std::str::from_utf8(&bytes[from..i])
                        .ok()
                        .and_then(|n| n.parse().ok());
                    if bytes.get(i) == Some(&b' ') {
                        i += 1;
                    }
                    match word {
                        "par" | "line" | "row" | "sect" | "page" => Some('\n'),
                        "tab" | "cell" => Some(' '),
                        "lquote" => Some('‘'),
                        "rquote" => Some('’'),
                        "ldblquote" => Some('“'),
                        "rdblquote" => Some('”'),
                        "bullet" => Some('•'),
                        "endash" => Some('–'),
                        "emdash" => Some('—'),
                        "uc" => {
                            now.1 = number.map_or(1, |n| n.clamp(0, 8) as usize);
                            None
                        }
                        "u" => {
                            // It is written as a signed number of 16 bits.
                            let letter = number.map(|n| (n & 0xffff) as u32);
                            if !now.0 {
                                out.extend(letter.and_then(char::from_u32));
                                skip = now.1;
                            }
                            None
                        }
                        "bin" => {
                            i = i.saturating_add(number.map_or(0, |n| n.max(0) as usize));
                            None
                        }
                        word => {
                            now.0 |= NO_TEXT.contains(&word);
                            None
                        }
                    }
                }
            }
            b'\r' | b'\n' => None,
            b => Some(windows_letter(b)),
        };
        if let Some(letter) = letter.filter(|_| !now.0) {
            if skip > 0 {
                skip -= 1;
            } else {
                out.push(letter);
            }
        }
    }
    Some(out)
}

fn half(b: &[u8], at: usize) -> Option<usize> {
    let two = b.get(at..at.checked_add(2)?)?;
    Some(usize::from(u16::from_le_bytes([two[0], two[1]])))
}

fn whole(b: &[u8], at: usize) -> Option<usize> {
    Some(half(b, at)? | half(b, at.checked_add(2)?)? << 16)
}

/// The document of Word 97 to 2003: a small file system ([MS-CFB]) with the stream `WordDocument`, whose text lies in
/// pieces that a table of another stream lists ([MS-DOC] 2.4.1).
fn word(bytes: &[u8]) -> Option<String> {
    let files = Compound::open(bytes)?;
    let document = files.stream("WordDocument")?;
    let flags = half(&document, 0x0a)?;
    // Another version, or behind a password.
    if half(&document, 0)? != 0xa5ec || flags & 0x0100 != 0 {
        return None;
    }
    let table = files.stream(if flags & 0x0200 != 0 {
        "1Table"
    } else {
        "0Table"
    })?;
    let (from, len) = (whole(&document, 0x1a2)?, whole(&document, 0x1a6)?);
    let list = table.get(from..from.checked_add(len)?)?;
    let mut at = 0;
    while list.get(at) == Some(&1) {
        at += 3 + half(list, at + 1)?;
    }
    if list.get(at) != Some(&2) {
        return None;
    }
    let pieces = list.get(at + 5..(at + 5).checked_add(whole(list, at + 1)?)?)?;
    let count = pieces.len().checked_sub(4)? / 12;
    // Behind the text itself come footnotes, headers and the like.
    let end = whole(&document, 0x4c)?;
    let mut out = String::new();
    // Inside a field's instruction, which Word does not show.
    let mut hidden = 0;
    for k in 0..count {
        let (first, last) = (whole(pieces, k * 4)?, whole(pieces, k * 4 + 4)?.min(end));
        let place = whole(pieces, (count + 1) * 4 + k * 8 + 2)?;
        let (narrow, place) = (place & 0x4000_0000 != 0, place & 0x3fff_ffff);
        for n in 0..last.saturating_sub(first) {
            let letter = match narrow {
                true => windows_letter(*document.get(place / 2 + n)?),
                false => char::from_u32(half(&document, place + 2 * n)? as u32).unwrap_or(' '),
            };
            match letter {
                '\u{13}' => hidden += 1,
                '\u{14}' | '\u{15}' if hidden > 0 => hidden -= 1,
                _ if hidden > 0 => {}
                '\r' | '\u{b}' | '\u{c}' => out.push('\n'),
                '\u{7}' | '\t' => out.push(' '),
                c if c < ' ' => {}
                c => out.push(c),
            }
        }
        if out.len() > MOST_LETTERS {
            break;
        }
    }
    Some(out)
}

fn numbers(b: &[u8]) -> impl Iterator<Item = usize> + '_ {
    let of = |n: &[u8; 4]| u32::from_le_bytes(*n) as usize;
    b.as_chunks::<4>().0.iter().map(of)
}

struct Compound<'a> {
    bytes: &'a [u8],
    sector: usize,
    next: Vec<usize>,
    small: usize,
    small_next: Vec<usize>,
    /// The name of each entry, its first sector and its length.
    entries: Vec<(String, usize, usize)>,
    /// Where the short streams lie.
    short: Vec<u8>,
}

impl<'a> Compound<'a> {
    fn open(bytes: &'a [u8]) -> Option<Self> {
        if !bytes.starts_with(&[0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1]) {
            return None;
        }
        let size = |at| half(bytes, at).filter(|s| (6..=12).contains(s));
        let mut out = Self {
            bytes,
            sector: 1 << size(0x1e)?,
            next: Vec::new(),
            small: 1 << size(0x20)?,
            small_next: Vec::new(),
            entries: Vec::new(),
            short: Vec::new(),
        };
        // The first 109 sectors of the table are named in the head; that is enough for seven megabytes.
        for k in 0..109 {
            let sector = whole(bytes, 0x4c + 4 * k)?;
            let Some(part) = out.sector(sector) else {
                break;
            };
            out.next.extend(numbers(part));
        }
        let small = out.chain(whole(bytes, 0x3c)?)?;
        out.small_next = numbers(&small).collect();
        for entry in out.chain(whole(bytes, 0x30)?)?.as_chunks::<128>().0 {
            let letters = half(entry, 0x40)?.min(64) / 2;
            let name = (0..letters.saturating_sub(1)).filter_map(|n| half(entry, 2 * n));
            let name = name.filter_map(|c| char::from_u32(c as u32)).collect();
            let place = (whole(entry, 0x74)?, whole(entry, 0x78)?);
            out.entries.push((name, place.0, place.1));
        }
        let root = out.entries.first()?.1;
        out.short = out.chain(root).unwrap_or_default();
        Some(out)
    }

    fn sector(&self, n: usize) -> Option<&'a [u8]> {
        let from = n.checked_add(1)?.checked_mul(self.sector)?;
        let end = from.checked_add(self.sector)?.min(self.bytes.len());
        self.bytes.get(from..end).filter(|s| !s.is_empty())
    }

    fn chain(&self, mut n: usize) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        // A chain that runs in a circle ends with the file's length.
        while out.len() <= self.bytes.len() {
            let Some(part) = self.sector(n) else {
                return Some(out);
            };
            out.extend_from_slice(part);
            n = *self.next.get(n)?;
        }
        None
    }

    fn stream(&self, name: &str) -> Option<Vec<u8>> {
        let (_, first, length) = self.entries.iter().find(|e| e.0 == name)?;
        if *length >= 4096 {
            let mut out = self.chain(*first)?;
            out.truncate(*length);
            return Some(out);
        }
        let (mut out, mut n) = (Vec::new(), *first);
        while out.len() < *length {
            let from = n.checked_mul(self.small)?;
            out.extend_from_slice(self.short.get(from..from.checked_add(self.small)?)?);
            n = *self.small_next.get(n)?;
        }
        out.truncate(*length);
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_text_loses_the_breaks_of_its_screen() {
        let text = b"TITLE\r\n\r\n\r\nThis line was broken because the screen was eighty letters wide, and\r\ngoes on here.\r\n- a point \x93of\x94 its own\r\n1. first\r\nshort\r\nlines\r\n";
        assert_eq!(
            joined(&windows_text(text)),
            [
                "TITLE",
                "",
                "This line was broken because the screen was eighty letters wide, and goes on here.",
                "- a point “of” its own",
                "1. first",
                "short",
                "lines"
            ]
        );
    }

    #[test]
    fn a_page_of_pictures_names_them() {
        let page =
            |body: &str| pictured(&format!("<html><title>T</title><body>{body}</body></html>"));
        let told =
            page("<IMG SRC=\"tree.png\"><img width=3 src='b.gif'><img src=\"tree.png\">").unwrap();
        assert!(told.ends_with(": tree.png, b.gif"), "{told}");
        assert_eq!(page("<p></p><img>"), None);
        assert_eq!(pictured("<img src=\"cut"), None);
    }

    #[test]
    fn a_page_keeps_its_words_alone() {
        let html = "<html><head><title>x</title><style>p {}</style></head><body><h1>War &amp; peace</h1>\n<p>One\ntwo<br>three &#147;four&#148; &unknown; <!-- <b>no</b> --><script>alert('<p>')</script><ul><li>five</li></ul><pre>a\nb</pre> c < d";
        assert_eq!(
            tidy(&page(html)),
            [
                "War & peace",
                "",
                "One two",
                "three “four” &unknown;",
                "",
                "• five",
                "",
                "a",
                "b c"
            ]
        );
    }

    #[test]
    fn rtf_keeps_its_words_alone() {
        let file = br"{\rtf1\ansi{\fonttbl{\f0 Times;}}{\*\generator x;}\pard Turn \b 5\b0 : \'93go\'94\par {\pict\bin3 }}}}{\u8364?} caf\'e9\line\{end\}}";
        assert_eq!(
            tidy(&rtf(file).unwrap()),
            ["Turn 5: “go”", "€ café", "{end}"]
        );
        assert!(rtf(b"{\\rtf1 }}").is_none());
        assert!(rtf(b"{\\rtf1 \\").is_none());
        assert!(rtf(b"plain").is_none());
    }

    #[test]
    fn a_broken_document_is_refused() {
        assert!(word(b"nothing").is_none());
        let mut bytes = vec![0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];
        bytes.resize(2048, 0);
        assert!(word(&bytes).is_none());
        (bytes[0x1e], bytes[0x20]) = (9, 6);
        assert!(word(&bytes).is_none());
    }

    #[test]
    fn manuals_are_known_by_their_names() {
        for name in [
            "ReadMe.txt",
            "1642read.txt",
            "PlayersNotes.txt",
            "strategy.txt",
        ] {
            assert!(named_so(name), "{name}");
        }
        for name in ["Rules.txt", "Events.txt", "BLOOD SKIN README.txt"] {
            assert!(!named_so(name), "{name}");
        }
    }
}
