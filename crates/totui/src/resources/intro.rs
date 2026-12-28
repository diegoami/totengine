//! What the author of a scenario tells before it begins: the box `@SCENARIO` in the text file that is named like the
//! scenario, as the original shows it once the file is chosen (`civ2.bak` `0x437740..0x437876`, the same at `0x41cb27`
//! and `0x4fae28`). `%STRING0` is the scenario's own name, `%STRING1` and `%STRING2` are its first and last date.
//! The file belongs to the installation: it is read with bounds, and what is not understood stays as it is written.
use super::{child, contained, decode, read};
use image::{imageops, RgbaImage};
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

/// The picture `Title.gif` beside a scenario, which the original has behind the box (`0x41c94a`): as it is, but no larger
/// than a screen has use for, and small enough for a place beside the words.
pub struct TitlePicture {
    pub large: RgbaImage,
    pub small: RgbaImage,
}

const LARGE: (u32, u32) = (1600, 1000);
const SMALL: (u32, u32) = (576, 576);

/// `size` within `room`, in its own proportions, and never enlarged.
pub fn within(size: (u32, u32), room: (u32, u32)) -> (u32, u32) {
    let (w, h) = (f64::from(size.0.max(1)), f64::from(size.1.max(1)));
    let by = (f64::from(room.0) / w).min(f64::from(room.1) / h).min(1.);
    let side = |v: f64| ((v * by).round() as u32).max(1);
    (side(w), side(h))
}

/// The scenario's title picture; `None` where there is none or it cannot be read. It comes under the same bounds as the
/// sheets ([`decode`]).
pub fn title_picture(home: &Path, relative: &str) -> Option<TitlePicture> {
    let relative = relative.replace('\\', "/");
    let (folder, _) = relative.rsplit_once('/')?;
    let root = home.canonicalize().ok()?;
    let dir = contained(&root, root.join(folder)).ok()?;
    let path = contained(&root, child(&dir, "title.gif").ok()??).ok()?;
    let mut picture = decode(&read(&path).ok()?).ok()?;
    if picture.width() < 32 || picture.height() < 32 {
        return None;
    }
    // Behind everything there is nothing: a picture with holes has the box's own dark there.
    for p in picture.pixels_mut().filter(|p| p[3] != 255) {
        *p = image::Rgba([0, 0, 0, 255]);
    }
    let fit = |picture: &RgbaImage, room| {
        let (w, h) = within(picture.dimensions(), room);
        match (w, h) == picture.dimensions() {
            true => picture.clone(),
            false => imageops::resize(picture, w, h, imageops::FilterType::Triangle),
        }
    };
    let large = fit(&picture, LARGE);
    let small = fit(&large, SMALL);
    Some(TitlePicture { large, small })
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
/// list, with `|` for an empty one: each is a line, and one goes on with the line before if its first word had hardly
/// any room there: authors break by hand.
fn options(line: &str) -> bool {
    line.trim_end().eq_ignore_ascii_case("@options")
}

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
    let lines: Vec<&str> = lines.take(MOST_LINES).collect();
    let long = |line: &str| line.trim().chars().count();
    let entries = lines.iter().skip_while(|l| !options(l)).skip(1);
    let widest = entries
        .take_while(|l| !l.starts_with('@'))
        .map(|l| long(l))
        .max();
    let mut list = false;
    let mut last = 0;
    for line in lines {
        list |= options(line);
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
            (0, Some(before)) if list => {
                let first = text.split(' ').next().map_or(0, long);
                !before.text.is_empty() && (last + 1 + first) * 10 > widest.unwrap_or(0) * 9
            }
            (0, Some(before)) => !before.text.is_empty() && !before.centred,
            // Broken by hand at the box's edge.
            (1, Some(before)) => {
                let small = rest.starts_with(|c: char| c.is_lowercase());
                flows && (small || !rest.starts_with(' ') && !ended(before))
            }
            _ => false,
        };
        last = long(line);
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
        let file = "@SCENARIO\n@title=By me\n^Words before.\n@listbox=20\n@options\n|\n|\n  House Rules:\n  1. Win it\n  2. Do not\n|\n\
                    The first plan is\nlonger than the\nother ones are.\n|\n@end\n";
        let lines = [
            "Words before.",
            "",
            "House Rules:",
            "1. Win it",
            "2. Do not",
            "",
            "The first plan is longer than the other ones are.",
        ];
        assert_eq!(text(file), lines);
    }

    #[test]
    fn a_title_picture_is_read_with_bounds() {
        let home = tempfile::tempdir().unwrap();
        let dir = home.path().join("Mine");
        std::fs::create_dir(&dir).unwrap();
        let of = || title_picture(home.path(), "Mine/a.scn");
        assert!(of().is_none());
        std::fs::write(dir.join("TITLE.GIF"), b"GIF89a and no more").unwrap();
        assert!(of().is_none());
        for (size, large, small) in [
            ((920, 600), (920, 600), (576, 376)),
            ((2000, 100), (1600, 80), (576, 29)),
            ((40, 50), (40, 50), (40, 50)),
        ] {
            let picture = RgbaImage::from_pixel(size.0, size.1, image::Rgba([9, 9, 9, 255]));
            picture.save(dir.join("TITLE.GIF")).unwrap();
            let found = of().unwrap();
            assert_eq!(found.large.dimensions(), large);
            assert_eq!(found.small.dimensions(), small);
        }
        RgbaImage::new(3, 3).save(dir.join("TITLE.GIF")).unwrap();
        assert!(of().is_none());
        assert_eq!(within((0, 7), (5, 5)), (1, 5));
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
        let padded = |size: usize| {
            let text = b"@SCENARIO\nHello\n@end\n".to_vec();
            let rest = std::iter::repeat_n(b'x', size - text.len());
            text.into_iter().chain(rest).collect::<Vec<u8>>()
        };
        std::fs::write(dir.join("ALPS.TXT"), padded(MOST_BYTES)).unwrap();
        assert!(of("Mine/alps.scn").is_some());
        std::fs::write(dir.join("ALPS.TXT"), padded(MOST_BYTES + 1)).unwrap();
        assert_eq!(of("Mine/alps.scn"), None);
    }
}
