//! The sounds of the chosen installation: which WAV files there are, and what is in them (#322).
//!
//! They are looked for as pictures are: the scenario's own folder `Sound`, that of the folder which lends to it, of the
//! game's family, of `Original`, and the installation's. The first file of a name counts, in any case of its letters. They
//! are for the ear alone: no part of an identity, a save or a rule. Whatever is missing or cannot be read is silence.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// More files than this in one folder are left out; the installation's own has about eighty.
const MOST_FILES: usize = 1000;
/// Four minutes of the installation's usual sound (22 kHz, one channel, eight bits).
const MOST_BYTES: u64 = 6 * 1024 * 1024;
/// Half an hour at 192 kbit/s.
const MOST_MUSIC: u64 = 45 * 1024 * 1024;
const LONGEST_NAME: usize = 80;

/// What a file sounds like: 16-bit samples, those of the channels in turn.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pcm {
    pub rate: u32,
    pub channels: u16,
    pub samples: Vec<i16>,
}

impl Pcm {
    pub fn seconds(&self) -> f64 {
        self.samples.len() as f64 / f64::from(self.channels.max(1)) / f64::from(self.rate.max(1))
    }
}

/// Where a folder of sounds stands in the order they are looked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Place {
    /// In the folder of a modpack that a new game is played with, and in the one above it.
    Modpack,
    BesideModpack,
    /// Beside the scenario, or in the folder of a game's family where that is played.
    Own,
    /// In the folder that lends to the scenario.
    Lent,
    Family,
    Original,
    Installation,
}

/// The files by their names in small letters.
#[derive(Debug, Clone, Default)]
pub struct SoundFiles {
    /// The pieces of the folder `Music` instead, MP3 files.
    music: bool,
    places: BTreeMap<Place, BTreeMap<String, PathBuf>>,
}

impl SoundFiles {
    pub fn music() -> Self {
        Self {
            music: true,
            ..Self::default()
        }
    }

    fn kind(&self) -> (&'static str, &'static str) {
        if self.music {
            ("music", ".mp3")
        } else {
            ("sound", ".wav")
        }
    }

    /// Takes up the folder `Sound` in `folder`, which lies in the installation `root`; both are resolved paths.
    pub fn add(&mut self, place: Place, root: &Path, folder: &Path) {
        let (folder_name, ending) = self.kind();
        let mut found = BTreeMap::new();
        for dir in entries(folder) {
            if !named(&dir, folder_name) {
                continue;
            }
            let Some(dir) = inside(root, &dir).filter(|d| d.is_dir()) else {
                continue;
            };
            for file in entries(&dir) {
                let Some(name) = file.file_name().and_then(|n| n.to_str()) else {
                    continue;
                };
                let name = name.to_ascii_lowercase();
                let plain = name.bytes().all(|b| b.is_ascii_graphic() || b == b' ');
                if !name.ends_with(ending) || !plain || name.len() > LONGEST_NAME {
                    continue;
                }
                if let Some(path) = inside(root, &file).filter(|p| p.is_file()) {
                    found.entry(name).or_insert(path);
                }
            }
        }
        if place == Place::Family {
            // Another game's sounds are not its own: without a file of that name the original is silent there.
            self.places.remove(&Place::Original);
        }
        if !found.is_empty() {
            self.places.insert(place, found);
        }
    }

    fn path(&self, name: &str) -> Option<&PathBuf> {
        self.places.values().find_map(|files| files.get(name))
    }

    /// The name by which a file is known here, if there is one. An event or a script may name it with a folder before it,
    /// in any case, and without its ending.
    pub fn find(&self, name: &str) -> Option<String> {
        let name = name.trim().rsplit(['/', '\\']).next()?.to_ascii_lowercase();
        let whole = format!("{name}{}", self.kind().1);
        [name, whole].into_iter().find(|n| self.path(n).is_some())
    }

    pub fn is_empty(&self) -> bool {
        self.places.is_empty()
    }

    /// The file as it is, for a player of its own.
    pub fn bytes(&self, name: &str) -> Option<Vec<u8>> {
        self.load(name, MOST_MUSIC)
    }

    fn load(&self, name: &str, most: u64) -> Option<Vec<u8>> {
        use std::io::Read;
        let mut bytes = Vec::new();
        let file = fs::File::open(self.path(name)?).ok()?;
        file.take(most + 1).read_to_end(&mut bytes).ok()?;
        (bytes.len() as u64 <= most).then_some(bytes)
    }

    /// What is in the file; `None` is silence.
    pub fn read(&self, name: &str) -> Option<Pcm> {
        parse(&self.load(name, MOST_BYTES)?)
    }
}

/// The first entries of a folder in the order of their names, so that two that differ in case alone are chosen alike.
fn entries(folder: &Path) -> Vec<PathBuf> {
    let all = fs::read_dir(folder).into_iter().flatten().flatten();
    let mut all: Vec<_> = all.take(MOST_FILES).map(|e| e.path()).collect();
    all.sort();
    all
}

fn named(path: &Path, name: &str) -> bool {
    let own = path.file_name().map(|n| n.to_string_lossy());
    own.is_some_and(|n| n.eq_ignore_ascii_case(name))
}

/// The path with its links resolved, if it does not lead out of the installation.
fn inside(root: &Path, path: &Path) -> Option<PathBuf> {
    path.canonicalize().ok().filter(|p| p.starts_with(root))
}

/// Reads a WAV file of plain samples, 8 or 16 bits, one or two channels. All files of Test of Time and of the scenarios
/// seen are such; others are silence.
pub fn parse(bytes: &[u8]) -> Option<Pcm> {
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let short = |at: usize| Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?));
    let long = |at: usize| Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    let mut at = 12;
    let mut format = None;
    while let (Some(name), Some(size)) = (bytes.get(at..at + 4), long(at + 4)) {
        let (from, size) = (at + 8, size as usize);
        match name {
            b"fmt " => {
                let (kind, channels, rate) = (short(from)?, short(from + 2)?, long(from + 4)?);
                let bits = short(from + 14)?;
                let known = kind == 1
                    && (1..=2).contains(&channels)
                    && (8000..=96_000).contains(&rate)
                    && (bits == 8 || bits == 16);
                if !known {
                    return None;
                }
                format = Some((channels, rate, bits));
            }
            b"data" => {
                let (channels, rate, bits) = format?;
                // Some files say more than they have.
                let data =
                    &bytes[from.min(bytes.len())..from.saturating_add(size).min(bytes.len())];
                let mut samples: Vec<i16> = if bits == 8 {
                    let wide = data.iter().map(|&b| (i16::from(b) - 128) << 8);
                    wide.collect()
                } else {
                    let pairs = data.as_chunks::<2>().0.iter();
                    pairs.map(|&pair| i16::from_le_bytes(pair)).collect()
                };
                samples.truncate(samples.len() / usize::from(channels) * usize::from(channels));
                return (!samples.is_empty()).then_some(Pcm {
                    rate,
                    channels,
                    samples,
                });
            }
            _ => {}
        }
        at = from.checked_add(size)?.checked_add(size & 1)?;
    }
    None
}

/// A small file of our own, for tests.
#[cfg(test)]
pub(crate) fn wav(rate: u32, channels: u16, bits: u16, data: &[u8]) -> Vec<u8> {
    let mut out = b"RIFF\0\0\0\0WAVELIST\x03\0\0\0abc\0fmt \x10\0\0\0\x01\0".to_vec();
    out.extend(channels.to_le_bytes());
    out.extend(rate.to_le_bytes());
    let frame = channels * bits / 8;
    out.extend((rate * u32::from(frame)).to_le_bytes());
    out.extend(frame.to_le_bytes());
    out.extend(bits.to_le_bytes());
    out.extend(b"data");
    out.extend((data.len() as u32).to_le_bytes());
    out.extend(data);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_samples_are_read_and_anything_else_is_silence() {
        let eight = parse(&wav(22_050, 1, 8, &[128, 255, 0])).unwrap();
        assert_eq!((eight.rate, eight.channels), (22_050, 1));
        assert_eq!(eight.samples, [0, 127 << 8, -128 << 8]);
        let sixteen = parse(&wav(44_100, 2, 16, &[1, 0, 255, 255, 9])).unwrap();
        assert_eq!((sixteen.channels, &sixteen.samples[..]), (2, &[1, -1][..]));
        // It says more than it has.
        let mut long = wav(22_050, 1, 8, &[128; 4]);
        let at = long.len() - 8;
        long[at..at + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(parse(&long).unwrap().samples.len(), 4);
        for bytes in [
            wav(22_050, 1, 8, &[]),
            wav(22_050, 3, 8, &[1; 9]),
            wav(22_050, 1, 24, &[1; 9]),
            wav(100, 1, 8, &[1; 9]),
            b"RIFF".to_vec(),
            Vec::new(),
        ] {
            assert_eq!(parse(&bytes), None);
        }
        // No cut and no broken byte makes it stumble.
        let whole = wav(22_050, 2, 16, &[7; 12]);
        for n in 0..whole.len() {
            let _ = parse(&whole[..n]);
            for value in [0, 255] {
                let mut broken = whole.clone();
                broken[n] = value;
                let _ = parse(&broken);
            }
        }
    }

    #[test]
    fn the_scenarios_own_file_comes_first_and_no_path_leads_out() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().join("game").canonicalize();
        assert!(root.is_err());
        fs::create_dir_all(home.path().join("game")).unwrap();
        let root = home.path().join("game").canonicalize().unwrap();
        let put = |path: &str, value: u8| {
            let path = root.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, wav(22_050, 1, 8, &[value])).unwrap();
        };
        put("Sound/STEP.WAV", 129);
        put("Sound/Only.wav", 130);
        put("Sound/notes.txt", 1);
        put("Mine/sOUND/step.wav", 131);
        put("Mine/Sound.wav", 1);
        let mut files = SoundFiles::default();
        assert!(files.is_empty());
        files.add(Place::Installation, &root, &root);
        let first = |files: &SoundFiles, name: &str| {
            let name = files.find(name)?;
            Some(files.read(&name)?.samples[0] >> 8)
        };
        assert_eq!(first(&files, "Step.wav"), Some(1));
        files.add(Place::Own, &root, &root.join("Mine"));
        assert_eq!(first(&files, "Step.wav"), Some(3));
        assert_eq!(first(&files, "sound\\STEP"), Some(3), "a script's way");
        assert_eq!(first(&files, " only.wav "), Some(2));
        for name in ["notes.txt", "gone.wav", "", "../Sound", "/"] {
            assert_eq!(files.find(name), None, "{name}");
        }
        // Found once, and gone or spoilt since.
        fs::write(root.join("Sound/Only.wav"), b"no sound").unwrap();
        assert_eq!(files.read("only.wav"), None);
        fs::remove_file(root.join("Sound/Only.wav")).unwrap();
        assert_eq!(files.read("only.wav"), None);
        let huge = fs::File::create(root.join("Sound/STEP.WAV")).unwrap();
        huge.set_len(MOST_BYTES + 1).unwrap();
        let mut only = SoundFiles::default();
        only.add(Place::Installation, &root, &root);
        assert_eq!(only.read("step.wav"), None);
        #[cfg(unix)]
        {
            let out = home.path().join("secret.wav");
            fs::write(&out, wav(22_050, 1, 8, &[1])).unwrap();
            std::os::unix::fs::symlink(&out, root.join("Mine/sOUND/out.wav")).unwrap();
            fs::create_dir_all(home.path().join("Sound")).unwrap();
            fs::write(home.path().join("Sound/far.wav"), b"RIFF").unwrap();
            fs::create_dir(root.join("Other")).unwrap();
            std::os::unix::fs::symlink(home.path().join("Sound"), root.join("Other/Sound"))
                .unwrap();
            files.add(Place::Own, &root, &root.join("Mine"));
            files.add(Place::Family, &root, &root.join("Other"));
            assert_eq!((files.find("out.wav"), files.find("far.wav")), (None, None));
        }
    }

    /// Every file of the installation is heard, but one of the original's that is empty.
    #[test]
    fn the_installations_files_are_all_plain() {
        let Some(home) = std::env::var_os("CIVTOT_HOME").map(PathBuf::from) else {
            return;
        };
        let root = home.canonicalize().unwrap();
        let mut heard = 0;
        for folder in ["", "Original", "Scifi", "Fantasy"] {
            let mut files = SoundFiles::default();
            files.add(Place::Own, &root, &root.join(folder));
            for name in files.places.values().flat_map(|f| f.keys()) {
                match files.read(name) {
                    Some(pcm) => heard += usize::from(pcm.seconds() > 0.),
                    None => {
                        let length = fs::metadata(files.path(name).unwrap()).unwrap().len();
                        assert_eq!(length, 0, "{folder}/{name}");
                    }
                }
            }
        }
        assert!(heard > 80, "{heard}");
    }
}
