//! Modpacks of our own making, good and bad. No file of anybody else's is used here; the owner's real ones were tried by hand
//! (`docs/tracks/fragments/game-kinds.md`).
use super::zip::{self, unpack};
use super::*;
use std::io::Write;

const RULES: &str = include_str!("../../../../engine/tests/fixtures/campaign-rules.txt");

struct Place(tempfile::TempDir);

impl Place {
    fn new() -> Self {
        let place = Self(tempfile::tempdir().unwrap());
        fs::create_dir_all(place.mods()).unwrap();
        place
    }

    fn mods(&self) -> PathBuf {
        self.0.path().join("Mods")
    }

    fn put(&self, name: &str, bytes: &[u8]) {
        let path = self.mods().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    }

    fn find(&self) -> Found {
        find(Path::new(""), &self.0.path().join("saves"))
    }

    fn one(&self) -> Modpack {
        let mut packs = self.find().packs;
        assert_eq!(packs.len(), 1);
        packs.remove(0)
    }
}

#[test]
fn a_folder_has_a_name_to_read() {
    for (folder, title, name) in [
        ("13174-modern_nations", "Modern Nations", "Modern Nations"),
        ("tot_hellas", "ToT Hellas", "ToT Hellas"),
        (
            "The war of the worlds_for everybody",
            "The War of the Worlds for Everybody",
            "The War of the Worlds",
        ),
        ("___", "Modpack", "Modpack"),
        ("a\u{7}b", "Ab", "Ab"),
        (
            "Donaudampfschifffahrtsgesellschaft",
            "Donaudampfschifffahrtsgesellschaft",
            "Donaudampfschifffahrtsg",
        ),
    ] {
        assert_eq!(
            (titled(folder).as_str(), called(folder).as_str()),
            (title, name)
        );
        assert!(Name::new(&called(folder)).is_ok());
    }
}

/// Files made to be copied over the installation lie some folders deep, with others that are not used.
#[test]
fn what_a_modpack_brings_is_found_and_said() {
    let p = Place::new();
    p.put(
        "my_mod/readme.txt",
        b"The long war of my town.\r\n\r\nIt has new units.\r\n\r\n-Anna and Bo\r\n",
    );
    p.put("my_mod/Town/Original/RULES.TXT", RULES.as_bytes());
    p.put("my_mod/Town/Original/Units.BMP", b"BM");
    p.put("my_mod/Town/Original/City.txt", b"@A\n");
    p.put("my_mod/Town/Original/sound/a.wav", b"");
    p.put("my_mod/Town/Original/scripts/a.lua", b"");
    p.put("my_mod/Town/Civ2.exe", b"MZ");
    p.put("my_mod/Town/Original/a.sav", b"");
    let m = p.one();
    assert_eq!(m.title, "My Mod");
    assert_eq!(m.about.as_deref(), Some("The long war of my town."));
    assert_eq!(m.by.as_deref(), Some("Anna and Bo"));
    assert_eq!(m.changes, ["rules", "units", "city names", "sounds"]);
    assert_eq!(
        m.unused,
        [
            "one Lua script",
            "one saved game or scenario",
            "one program"
        ]
    );
    assert_eq!(
        (m.fault.clone(), m.kinds(), m.is_old()),
        (None, vec![Kind::Original], true)
    );
    assert!(!m.for_a_scenario);
    assert!(m.folder.ends_with("Town/Original"));
}

#[test]
fn a_modpack_without_rules_goes_with_every_kind() {
    let p = Place::new();
    p.put("pictures/units.bmp", b"BM");
    p.put(
        "pictures/readme.txt",
        b"Pictures for the scenario of the four kings\n",
    );
    let m = p.one();
    assert_eq!(m.kinds(), Kind::ALL);
    assert!(m.for_a_scenario);
    assert_eq!((m.by, m.fault), (None, None));
}

/// What cannot be read is said in a sentence, with the line.
#[test]
fn broken_rules_are_told_with_their_line() {
    let bad = |bytes: &[u8]| {
        let p = Place::new();
        p.put("bad/Rules.txt", bytes);
        p.one().fault.unwrap()
    };
    let text = |line: &str| format!("; mine\n@COSMIC\n3\n{line}\n").into_bytes();
    assert_eq!(
        bad(&text("99999")),
        "Its Rules.txt cannot be read: line 4, has a number that is too large."
    );
    assert_eq!(
        bad(&text("1, -99999999999999999999999")),
        "Its Rules.txt cannot be read: line 4, has a number that is too large."
    );
    assert_eq!(
        bad(&text("a\0b")),
        "Its Rules.txt cannot be read: line 4, is no text."
    );
    assert_eq!(
        bad(&text(&"x".repeat(2001))),
        "Its Rules.txt cannot be read: line 4, is too long."
    );
    assert_eq!(
        bad(b"MZ nothing"),
        "Its Rules.txt cannot be read: it has no table."
    );
    let p = Place::new();
    p.put("good/Rules.txt", &text("32767 ; 99999 is only a remark"));
    // A row of bits is no number.
    p.put("bits/Rules.txt", &text("10000000000000000"));
    // Nor is one of a table that has names.
    p.put("else/Rules.txt", b"@LEADERS2\n01200000\n");
    assert!(p.find().packs.iter().all(|m| m.fault.is_none()));
    let p = Place::new();
    p.put("empty/notes.doc", b"");
    assert_eq!(
        p.one().fault.as_deref(),
        Some("It has no Rules.txt and none of the game's pictures.")
    );
}

/// A link leads nowhere, whether to a file or to a folder.
#[cfg(unix)]
#[test]
fn links_are_not_followed() {
    use std::os::unix::fs::symlink;
    let p = Place::new();
    let outside = tempfile::tempdir().unwrap();
    fs::write(outside.path().join("Rules.txt"), RULES).unwrap();
    symlink(outside.path(), p.mods().join("linked")).unwrap();
    fs::create_dir(p.mods().join("with")).unwrap();
    symlink(
        outside.path().join("Rules.txt"),
        p.mods().join("with/Rules.txt"),
    )
    .unwrap();
    symlink(outside.path(), p.mods().join("with/Original")).unwrap();
    assert_eq!(
        p.one().fault.as_deref(),
        Some("It has no Rules.txt and none of the game's pictures.")
    );
}

/// One file of an archive as a hostile hand can write it.
#[derive(Clone)]
struct Packed {
    name: Vec<u8>,
    bytes: Vec<u8>,
    deflated: bool,
    /// What the list says of it instead of the truth.
    size: Option<u32>,
    sum: Option<u32>,
    flags: u16,
    mode: u32,
}

fn packed(name: &str, bytes: &[u8]) -> Packed {
    Packed {
        name: name.into(),
        bytes: bytes.into(),
        deflated: true,
        size: None,
        sum: None,
        flags: 0,
        mode: 0o100_644,
    }
}

fn archive(files: &[Packed]) -> Vec<u8> {
    let (mut out, mut list) = (Vec::new(), Vec::new());
    for f in files {
        let body = match f.deflated {
            true => {
                let mut e =
                    flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::best());
                e.write_all(&f.bytes).unwrap();
                e.finish().unwrap()
            }
            false => f.bytes.clone(),
        };
        let mut sum = flate2::Crc::new();
        sum.update(&f.bytes);
        let sum = f.sum.unwrap_or(sum.sum());
        let size = f.size.unwrap_or(f.bytes.len() as u32);
        let at = out.len() as u32;
        let method = if f.deflated { 8u16 } else { 0 };
        let mut common = Vec::new();
        for n in [20, f.flags, method, 0, 0] {
            common.extend(n.to_le_bytes());
        }
        for n in [sum, body.len() as u32, size] {
            common.extend(n.to_le_bytes());
        }
        common.extend((f.name.len() as u16).to_le_bytes());
        common.extend(0u16.to_le_bytes());
        out.extend(b"PK\x03\x04");
        out.extend(&common);
        out.extend(&f.name);
        out.extend(&body);
        list.extend(b"PK\x01\x02");
        list.extend((3u16 << 8 | 20).to_le_bytes());
        list.extend(&common);
        list.extend([0; 6]);
        list.extend((f.mode << 16).to_le_bytes());
        list.extend(at.to_le_bytes());
        list.extend(&f.name);
    }
    let (at, count) = (out.len() as u32, files.len() as u16);
    out.extend(&list);
    out.extend(b"PK\x05\x06\0\0\0\0");
    out.extend([count.to_le_bytes(), count.to_le_bytes()].concat());
    out.extend((list.len() as u32).to_le_bytes());
    out.extend(at.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    out
}

/// Unpacks it; whatever comes of it, nothing lies beside its folder afterwards.
fn try_to_unpack(p: &Place, bytes: &[u8]) -> Result<zip::Unpacked, String> {
    p.put("mine.zip", bytes);
    let out = unpack(&p.mods().join("mine.zip"), &p.mods());
    let mut there: Vec<String> = entries(&p.mods()).into_iter().map(|e| e.0).collect();
    there.retain(|n| n != "mine.zip");
    assert_eq!(there, if out.is_ok() { vec!["mine"] } else { vec![] });
    let above: Vec<String> = entries(p.0.path()).into_iter().map(|e| e.0).collect();
    assert_eq!(above, ["Mods"]);
    out
}

#[test]
fn an_archive_is_unpacked_without_its_programs() {
    let p = Place::new();
    let long = b"a town ".repeat(40_000);
    let mut whole = packed("My Mod\\Original\\City.txt", b"names");
    whole.deflated = false;
    let mut link = packed("My Mod/link", b"/etc/passwd");
    link.mode = 0o120_777;
    let files = [
        packed("My Mod/", b""),
        packed("My Mod/Original/Rules.txt", RULES.as_bytes()),
        whole,
        packed("My Mod/long.txt", &long),
        packed("My Mod/Civ2.EXE", b"MZ"),
        packed("My Mod/Install.bat", b"del *"),
        link,
    ];
    p.put("mine.zip", &archive(&files));
    let found = p.find();
    assert_eq!((found.packs.len(), found.archives.len()), (0, 1));
    assert!(found.archives[0].zip);
    let done = try_to_unpack(&p, &archive(&files)).unwrap();
    assert_eq!(done.files, 3);
    assert_eq!(done.programs, ["Civ2.EXE", "Install.bat"]);
    let inside = p.mods().join("mine/My Mod");
    assert_eq!(fs::read(inside.join("long.txt")).unwrap(), long);
    assert_eq!(
        fs::read(inside.join("Original/City.txt")).unwrap(),
        b"names"
    );
    for none in ["Civ2.EXE", "Install.bat", "link"] {
        assert!(inside.join(none).symlink_metadata().is_err(), "{none}");
    }
    assert_eq!(p.one().changes, ["rules", "city names"]);
    // It does not take the place of a folder that is there.
    let again = unpack(&p.mods().join("mine.zip"), &p.mods());
    assert_eq!(again, Err("a folder of this name is there already".into()));
}

/// No name leads out of the new folder, and one bad name spoils the whole archive.
#[test]
fn an_archive_writes_nowhere_else() {
    let two = |name| archive(&[packed("good.txt", b"good"), packed(name, b"evil")]);
    assert_eq!(
        try_to_unpack(&Place::new(), &two("a/b.txt")).unwrap().files,
        2
    );
    for name in [
        "../evil.txt",
        "a/../../evil.txt",
        "..\\evil.txt",
        "/evil.txt",
        "\\\\host\\share\\evil.txt",
        "C:\\evil.txt",
        "C:evil.txt",
        "a//b.txt",
        "./a.txt",
        "a/./b.txt",
        "a.txt:stream",
        "CON",
        "a/nul.txt",
        "COM1.txt",
        "a\0b.txt",
        "a\nb.txt",
        "ends.txt.",
        "ends ",
        "",
        "a/b/c/d/e/f/g/h/i/j/k/l/m.txt",
    ] {
        let p = Place::new();
        assert_eq!(
            try_to_unpack(&p, &two(name)),
            Err("a file in it would be written to another place".into()),
            "{name:?}"
        );
    }
}

#[test]
fn a_damaged_or_lying_archive_leaves_nothing() {
    let good = packed("a.txt", b"some words that stand here");
    let with = |change: fn(&mut Packed)| {
        let mut f = good.clone();
        change(&mut f);
        try_to_unpack(&Place::new(), &archive(&[packed("first.txt", b"first"), f]))
    };
    let damaged = Err("the archive is damaged".to_string());
    // More bytes come out than the list says, fewer, or others.
    assert_eq!(with(|f| f.size = Some(5)), damaged);
    assert_eq!(with(|f| f.size = Some(500)), damaged);
    assert_eq!(with(|f| f.sum = Some(7)), damaged);
    assert_eq!(
        with(|f| f.flags = 1),
        Err("its files are locked with a password".into())
    );
    assert_eq!(
        with(|f| f.size = Some(u32::MAX)),
        Err("it is larger than 800 MB".into())
    );
    // Cut short anywhere, or with any one byte changed, it is refused or gives true files; it never stops the program.
    let whole = archive(&[good.clone(), packed("b/c.txt", &[7; 300])]);
    for end in 0..whole.len() {
        assert!(
            try_to_unpack(&Place::new(), &whole[..end]).is_err(),
            "{end}"
        );
    }
    for at in 0..whole.len() {
        let mut other = whole.clone();
        other[at] ^= 0xff;
        let p = Place::new();
        if try_to_unpack(&p, &other).is_ok() {
            for (_, path, folder) in entries(&p.mods().join("mine")) {
                let bytes = if folder {
                    continue;
                } else {
                    fs::read(path).unwrap()
                };
                assert!(bytes == good.bytes || bytes == [7; 300]);
            }
        }
    }
    let many = vec![packed("a.txt", b""); 5001];
    assert_eq!(
        try_to_unpack(&Place::new(), &archive(&many)),
        Err("it has more than 5000 files".into())
    );
}

/// A game that has begun finds its modpack by name and mark, whatever its folder is called by now, and says what is wrong otherwise.
#[test]
fn the_modpack_of_a_game_is_known_by_its_mark() {
    let place = Place::new();
    for name in ["Broken", "New", "Old"] {
        place.put(&format!("{name}/Rules.txt"), RULES.as_bytes());
    }
    let mut found = place.find();
    for p in &mut found.packs {
        p.title = format!("The {}", p.name);
    }
    let word = |name: &str, mark: u64| Word {
        mark,
        name: Name::new(name).unwrap(),
    };
    // What each folder holds now: its mark.
    let load = |p: &Modpack| match p.name.as_str() {
        "Old" => Ok(("old", word("Old", 1))),
        "New" => Ok(("new", word("New", 2))),
        _ => Err("Its rules cannot be played.".to_string()),
    };
    let game = |name: &str, mark: u64| found.of_a_game(word(name, mark), Kind::Original, load);
    assert_eq!(game("Old", 1), Ok(Some("old")));
    assert_eq!(game("Renamed", 2), Ok(Some("new")), "by its mark");
    assert_eq!(
        game("Old", 2),
        Ok(Some("new")),
        "the name belongs to another now"
    );
    assert_eq!(game("Old", 3), Err(Gone::Another));
    assert_eq!(game("Lost", 3), Err(Gone::NotHere));
    let why = "Its rules cannot be played.".to_string();
    assert_eq!(game("Broken", 3), Err(Gone::Broken(why)));
    // Pictures alone decide nothing.
    assert_eq!(game("Lost", 0), Ok(None));
    assert_eq!(found.named("new").unwrap().name, "New");
    assert_eq!(found.named(" the OLD ").unwrap().name, "Old");
    assert!(found.named("Ol").is_none());
}
