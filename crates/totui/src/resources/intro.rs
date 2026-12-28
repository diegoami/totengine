//! What the author of a scenario tells before it begins: the box `@SCENARIO` in the text file that is named like the
//! scenario, as the original shows it once the file is chosen (`civ2.bak` `0x437740..0x437876`, the same at `0x41cb27`
//! and `0x4fae28`). `%STRING0` is the scenario's own name, `%STRING1` and `%STRING2` are its first and last date.
//! The file belongs to the installation: it is read with bounds, and what is not understood stays as it is written.
use super::{child, contained, read};
use std::path::Path;

const MOST_BYTES: usize = 256 * 1024;
const MOST_LINES: usize = 600;
const MOST_LETTERS: usize = 400;
/// A line this long was broken for the width of the original's box, not by its sense.
const FULL_LINE: usize = 60;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Paragraph {
    /// Empty between two parts of the text.
    pub text: String,
    pub centred: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Introduction {
    /// The box's title; the scenario's name mostly.
    pub title: String,
    pub text: Vec<Paragraph>,
}

/// The box beside the scenario `relative` of the installation `home`; `None` where its author wrote none.
pub fn beside(home: &Path, relative: &str, strings: [&str; 3]) -> Option<Introduction> {
    let relative = relative.replace('\\', "/");
    let (folder, file) = relative.rsplit_once('/')?;
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    let root = home.canonicalize().ok()?;
    let dir = contained(&root, root.join(folder)).ok()?;
    let path = contained(&root, child(&dir, &format!("{stem}.txt")).ok()??).ok()?;
    if path.metadata().ok()?.len() > MOST_BYTES as u64 {
        return None;
    }
    read_box(&windows_text(&read(&path).ok()?), strings)
}

/// The bytes as Windows wrote them, with its quotation marks and dashes.
fn windows_text(bytes: &[u8]) -> String {
    let letter = |&b: &u8| match b {
        0x85 => '…',
        0x91 => '‘',
        0x92 => '’',
        0x93 => '“',
        0x94 => '”',
        0x95 => '•',
        0x96 => '–',
        0x97 => '—',
        0x80..=0x9f => ' ',
        b => b as char,
    };
    bytes.iter().map(letter).collect()
}

/// `^` begins a new line and `^^` a centred one; a line without either goes on with the line before. Empty lines stay
/// (the box is opened with bit `0x04000000`, `0x5615be`). An author's long text can also stand as the entries of a
/// list, with `|` for an empty one: those flow too.
fn read_box(file: &str, strings: [&str; 3]) -> Option<Introduction> {
    let mut lines = file.lines().map(str::trim_end);
    lines.find(|l| l.eq_ignore_ascii_case("@SCENARIO"))?;
    let filled = |text: &str| {
        let text = (text.chars().take(MOST_LETTERS))
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect::<String>();
        let named = ["%STRING0", "%STRING1", "%STRING2"].iter().zip(strings);
        named.fold(text, |t, (word, value)| t.replace(word, value))
    };
    let mut out = Introduction::default();
    // The line before was a long one that the next may go on with.
    let mut flows = false;
    for line in lines.take(MOST_LINES) {
        if let Some(word) = line.strip_prefix('@') {
            let word = word.to_ascii_lowercase();
            if word.starts_with("title=") {
                out.title = filled(line["@title=".len()..].trim());
            } else if !["width", "options", "listbox", "text", "x=", "y="]
                .iter()
                .any(|w| word.starts_with(w))
            {
                break;
            }
            continue;
        }
        let (mark, rest) = match (line.strip_prefix("^^"), line.strip_prefix('^')) {
            (Some(rest), _) => (2, rest),
            (None, Some(rest)) => (1, rest),
            (None, None) => (0, line),
        };
        let words = filled(rest);
        let text = words.split_whitespace().collect::<Vec<_>>().join(" ");
        if text.is_empty() || text == "|" {
            out.text.push(Paragraph::default());
            flows = false;
            continue;
        }
        let ended = |p: &Paragraph| p.text.ends_with(['.', '!', '?', ':', ';', '"', '”']);
        let on = match (mark, out.text.last()) {
            (0, Some(before)) => !before.text.is_empty() && !before.centred,
            // Broken by hand at the box's edge.
            (1, Some(before)) => {
                let small = rest.starts_with(|c: char| c.is_lowercase());
                flows && (small || !rest.starts_with(' ') && !ended(before))
            }
            _ => false,
        };
        flows = mark != 2 && line.chars().count() >= FULL_LINE;
        match out.text.last_mut().filter(|_| on) {
            Some(before) => {
                before.text.push(' ');
                before.text.push_str(&text);
            }
            None => out.text.push(Paragraph {
                text,
                centred: mark == 2,
            }),
        }
    }
    let empty = |p: &Paragraph| p.text.is_empty();
    out.text.dedup_by(|a, b| empty(a) && empty(b));
    if out.text.last().is_some_and(empty) {
        out.text.pop();
    }
    if out.text.first().is_some_and(empty) {
        out.text.remove(0);
    }
    (!out.text.is_empty()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(file: &str) -> Vec<String> {
        let found = read_box(file, ["Alps", "May 3", "June 4"]).unwrap();
        let line = |p: Paragraph| format!("{}{}", if p.centred { "^" } else { "" }, p.text);
        found.text.into_iter().map(line).collect()
    }

    #[test]
    fn carets_break_and_centre_and_the_rest_flows() {
        let file = "x\n@SCENARIO\r\n@width=470\r\n@title=%STRING0\r\n^^Length: %STRING1 to %STRING2\r\n^\r\n^\r\n\
                    You are\r\nHannibal.\r\n^1. Win\r\n^2. Lose\r\n\r\nMore\r\n@end -- here\r\nnot this\r\n";
        let found = read_box(file, ["Alps", "May 3", "June 4"]).unwrap();
        assert_eq!(found.title, "Alps");
        let lines = [
            "^Length: May 3 to June 4",
            "",
            "You are Hannibal.",
            "1. Win",
            "2. Lose",
            "",
            "More",
        ];
        assert_eq!(text(file), lines);
    }

    #[test]
    fn a_line_broken_at_the_edge_of_the_box_goes_on() {
        let long = "Volsang was frozen solid in his fortress in the far south, and everyone";
        let file =
            format!("@SCENARIO\n^{long}\n^Knew it.\n^      Over the years\n^{long}.\n^Then\n");
        let lines = [
            format!("{long} Knew it."),
            "Over the years".into(),
            format!("{long}."),
            "Then".into(),
        ];
        assert_eq!(text(&file), lines);
    }

    #[test]
    fn a_text_in_a_list_is_read_as_well() {
        let file = "@SCENARIO\n@title=By me\n@listbox=20\n@options\n|\n|\nPlan A:\n|\nThe first\nplan.\n|\n@end\n";
        assert_eq!(text(file), ["Plan A:", "", "The first plan."]);
    }

    #[test]
    fn nothing_or_nonsense_is_no_introduction() {
        assert_eq!(read_box("@OTHER\nwords\n", [""; 3]), None);
        assert_eq!(
            read_box("@SCENARIO\n@title=A\n^\n^^\n@end\n", [""; 3]),
            None
        );
        let odd = format!("@SCENARIO\n@TITLE=\u{e9}\n@\n{}", "x\n".repeat(9));
        assert_eq!(read_box(&odd, [""; 3]), None);
        let endless = format!("@SCENARIO\n{}", "^word \u{1}\n".repeat(5000));
        assert_eq!(read_box(&endless, [""; 3]).unwrap().text.len(), MOST_LINES);
        assert_eq!(windows_text(b"a\x92s \x96 \x9d"), "a’s –  ");
    }

    #[test]
    fn the_file_named_like_the_scenario_is_taken_and_none_outside() {
        let home = tempfile::tempdir().unwrap();
        let dir = home.path().join("Mine");
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(dir.join("ALPS.TXT"), "@SCENARIO\n@title=%STRING0\nHello\n").unwrap();
        let of = |path: &str| beside(home.path(), path, ["Name", "", ""]);
        assert_eq!(of("Mine/alps.scn").unwrap().title, "Name");
        assert_eq!(of("Mine/other.scn"), None);
        assert_eq!(of("../Mine/alps.scn"), None);
        assert_eq!(of("alps.scn"), None);
        std::fs::write(dir.join("ALPS.TXT"), vec![b'x'; MOST_BYTES + 1]).unwrap();
        assert_eq!(of("Mine/alps.scn"), None);
    }
}
