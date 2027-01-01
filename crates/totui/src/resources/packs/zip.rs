//! Unpacks a ZIP file into a new folder of our own, with nothing in it that could be run and nothing outside that folder.
//!
//! The file is somebody's, and so is everything that it says. A name with a drive, a root, `..`, a control character or a
//! stream is refused and with it the whole archive, as are encrypted files and sizes beyond the limits; links are left out. What is
//! read of a file ends at the size that the list names, and its sum must be right.

use std::fs;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

const MOST_FILES: usize = 5000;
const MOST_BYTES: u64 = 800 * 1024 * 1024;
const MOST_OF_ONE: u64 = 200 * 1024 * 1024;
const MOST_LIST: u64 = 8 * 1024 * 1024;

/// Never written and never run.
pub const PROGRAMS: [&str; 24] = [
    "exe", "dll", "bat", "cmd", "com", "scr", "pif", "msi", "msp", "ps1", "vbs", "vbe", "js",
    "jse", "wsf", "wsh", "hta", "lnk", "url", "reg", "jar", "sh", "cpl", "inf",
];

/// What was unpacked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unpacked {
    pub folder: PathBuf,
    pub files: usize,
    /// The programs that were left out, by their names.
    pub programs: Vec<String>,
}

struct Entry {
    name: String,
    method: u16,
    sum: u32,
    packed: u64,
    size: u64,
    at: u64,
    link: bool,
}

fn two(b: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(b.get(at..at + 2)?.try_into().ok()?))
}

fn four(b: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(b.get(at..at + 4)?.try_into().ok()?))
}

/// A name with `/` between its folders; `None` if it leads anywhere else than into the new folder. A part ends with neither a
/// dot nor a blank, which Windows drops: so `.` and `..` are none either.
fn safe(name: &str) -> Option<String> {
    let name = name.replace('\\', "/");
    let inside = name.trim_end_matches('/');
    let part = |p: &str| {
        let stem = p.split('.').next().unwrap_or(p).to_ascii_lowercase();
        let device = matches!(stem.as_str(), "con" | "prn" | "aux" | "nul")
            || (stem.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt")))
                && stem.ends_with(|c: char| c.is_ascii_digit());
        let other = p.contains(|c: char| c.is_control() || ":*?\"<>|".contains(c));
        !p.is_empty() && p.len() <= 150 && !device && !other && !p.ends_with(['.', ' '])
    };
    let deep = inside.split('/').count() <= 12;
    (deep && inside.split('/').all(part)).then(|| name.clone())
}

const BROKEN: &str = "the archive is damaged";

fn list(file: &mut fs::File) -> Result<Vec<Entry>, String> {
    let broken = || BROKEN.to_string();
    let long = file.metadata().map_err(|e| e.to_string())?.len();
    // The end of the list, which a remark of up to 64 KB may follow.
    let tail = long.min(22 + 65_535);
    file.seek(SeekFrom::Start(long - tail))
        .map_err(|e| e.to_string())?;
    let mut end = Vec::new();
    file.take(tail)
        .read_to_end(&mut end)
        .map_err(|e| e.to_string())?;
    let found = (0..end.len().saturating_sub(21))
        .rev()
        .find(|&i| end[i..].starts_with(b"PK\x05\x06"));
    let end = &end[found.ok_or("it is no ZIP file")?..];
    let count = usize::from(two(end, 10).ok_or_else(broken)?);
    let (bytes, at) = (
        four(end, 12).ok_or_else(broken)?,
        four(end, 16).ok_or_else(broken)?,
    );
    let (bytes, at) = (u64::from(bytes), u64::from(at));
    if count == 0xffff || at == 0xffff_ffff {
        return Err("it is of the kind for very large files, which is not read here".into());
    }
    if count > MOST_FILES || bytes > MOST_LIST {
        return Err(format!("it has more than {MOST_FILES} files"));
    }
    if at.checked_add(bytes).is_none_or(|end| end > long) {
        return Err(broken());
    }
    file.seek(SeekFrom::Start(at)).map_err(|e| e.to_string())?;
    let mut list = Vec::new();
    file.take(bytes)
        .read_to_end(&mut list)
        .map_err(|e| e.to_string())?;
    let (mut entries, mut rest) = (Vec::new(), list.as_slice());
    for _ in 0..count {
        if !rest.starts_with(b"PK\x01\x02") {
            return Err(broken());
        }
        let n = |at| four(rest, at).map(u64::from).ok_or_else(broken);
        let w = |at| two(rest, at).ok_or_else(broken);
        let (name, more, remark) = (w(28)?, w(30)?, w(32)?);
        let (name, more, remark) = (usize::from(name), usize::from(more), usize::from(remark));
        let raw = rest.get(46..46 + name).ok_or_else(broken)?;
        // Bit 11: the name is UTF-8. Else it is in the letters of some old system; only plain ones are sure.
        let name_of = String::from_utf8(raw.to_vec()).unwrap_or_else(|_| tot_kit::latin1(raw));
        if w(8)? & 1 != 0 {
            return Err("its files are locked with a password".into());
        }
        let unix = w(4)? >> 8 == 3;
        entries.push(Entry {
            name: safe(&name_of).ok_or("a file in it would be written to another place")?,
            method: w(10)?,
            sum: n(16)? as u32,
            packed: n(20)?,
            size: n(24)?,
            at: n(42)?,
            link: unix && (n(38)? >> 16) & 0o170_000 == 0o120_000,
        });
        rest = rest.get(46 + name + more + remark..).ok_or_else(broken)?;
    }
    Ok(entries)
}

fn program(name: &str) -> bool {
    let end = name.rsplit_once('.').map(|(_, end)| end.to_lowercase());
    end.is_some_and(|end| PROGRAMS.contains(&end.as_str()))
}

fn write(file: &mut fs::File, entry: &Entry, to: &Path) -> Result<(), String> {
    let broken = || BROKEN.to_string();
    let io = |e: std::io::Error| e.to_string();
    file.seek(SeekFrom::Start(entry.at)).map_err(io)?;
    let mut head = [0; 30];
    file.read_exact(&mut head).map_err(|_| broken())?;
    if !head.starts_with(b"PK\x03\x04") {
        return Err(broken());
    }
    let skip = i64::from(two(&head, 26).unwrap_or(0)) + i64::from(two(&head, 28).unwrap_or(0));
    file.seek(SeekFrom::Current(skip)).map_err(io)?;
    let packed = file.take(entry.packed);
    let mut plain: Box<dyn Read> = match entry.method {
        0 => Box::new(packed),
        8 => Box::new(flate2::read::DeflateDecoder::new(packed)),
        _ => return Err("it is packed in a way that is not read here".into()),
    };
    let mut out = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(to)
        .map_err(io)?;
    let (mut sum, mut left) = (flate2::Crc::new(), entry.size);
    let mut part = vec![0; 64 * 1024];
    loop {
        let n = plain.read(&mut part).map_err(|_| broken())?;
        if n == 0 {
            break;
        }
        left = left.checked_sub(n as u64).ok_or_else(broken)?;
        sum.update(&part[..n]);
        out.write_all(&part[..n]).map_err(io)?;
    }
    match left == 0 && sum.sum() == entry.sum {
        true => Ok(()),
        false => Err(broken()),
    }
}

/// Unpacks `archive` into a new folder in `into`, named as the file is. Either all of it is there afterwards or nothing.
pub fn unpack(archive: &Path, into: &Path) -> Result<Unpacked, String> {
    let stem = archive.file_stem().and_then(|s| s.to_str());
    let stem = stem.filter(|s| safe(s).is_some() && !s.starts_with('.'));
    let folder = into.join(stem.ok_or("its name cannot be that of a folder")?);
    if folder.symlink_metadata().is_ok() {
        return Err("a folder of this name is there already".into());
    }
    let mut file = fs::File::open(archive).map_err(|e| e.to_string())?;
    let entries = list(&mut file)?;
    let whole = entries.iter().map(|e| e.size).sum::<u64>();
    if whole > MOST_BYTES || entries.iter().any(|e| e.size > MOST_OF_ONE) {
        return Err(format!("it is larger than {} MB", MOST_BYTES >> 20));
    }
    let stage = tempfile::Builder::new()
        .prefix(".unpacking-")
        .tempdir_in(into)
        .map_err(|e| e.to_string())?;
    let (mut files, mut programs) = (0, Vec::new());
    for entry in &entries {
        if entry.link {
            continue;
        }
        let to = stage.path().join(entry.name.trim_end_matches('/'));
        if entry.name.ends_with('/') {
            fs::create_dir_all(&to).map_err(|e| e.to_string())?;
        } else if program(&entry.name) {
            let name = entry.name.rsplit('/').next().unwrap_or(&entry.name);
            programs.push(name.to_string());
        } else {
            if let Some(above) = to.parent() {
                fs::create_dir_all(above).map_err(|e| e.to_string())?;
            }
            write(&mut file, entry, &to)?;
            files += 1;
        }
    }
    fs::rename(stage.path(), &folder).map_err(|e| e.to_string())?;
    // The folder has gone under its own name; there is nothing left to remove.
    let _ = stage.keep();
    Ok(Unpacked {
        folder,
        files,
        programs,
    })
}
