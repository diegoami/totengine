use super::*;
use image::{DynamicImage, Rgba};
use std::sync::atomic::{AtomicU64, Ordering};

pub(super) struct Fixture(pub(super) PathBuf);
impl Fixture {
    pub(super) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "totengine-resources-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(path.join("Original")).unwrap();
        fs::write(path.join("Rules.txt"), b"@COSMIC\n3\n").unwrap();
        for stem in ["Terrain1", "Units", "Cities"] {
            fs::write(path.join(format!("{stem}.BMP")), encoded(ImageFormat::Bmp)).unwrap();
        }
        Self(path)
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
pub(super) fn encoded(format: ImageFormat) -> Vec<u8> {
    let image = DynamicImage::ImageRgba8(RgbaImage::from_fn(4, 4, |x, y| {
        Rgba([(x * 50) as u8, (y * 50) as u8, 0, 255])
    }));
    let mut output = Cursor::new(Vec::new());
    image.write_to(&mut output, format).unwrap();
    output.into_inner()
}

#[test]
fn bmp_and_gif_decode_and_invalid_data_is_bounded() {
    for format in [ImageFormat::Bmp, ImageFormat::Gif] {
        let image = decode(&encoded(format)).unwrap();
        assert_eq!(image.dimensions(), (4, 4));
        assert_eq!(image.get_pixel(0, 0).0, [0, 0, 0, 255]);
        assert_eq!(image.get_pixel(3, 3).0, [150, 150, 0, 255]);
    }
    assert!(decode(b"not an image").is_err());
    let mut bad = encoded(ImageFormat::Bmp);
    bad[18..22].copy_from_slice(&100_000i32.to_le_bytes());
    assert!(decode(&bad).is_err());
    assert!(decode(&bad[..20]).is_err());
}

#[test]
fn scenario_text_identity_uses_captured_bytes_without_changing_legacy_identity() {
    let f = Fixture::new();
    let labels = f.0.join("Labels.txt");
    let describe = f.0.join("Describe.txt");
    fs::write(&labels, "@LABELS\n2\nB.C.\nA.D.\n").unwrap();
    fs::write(&describe, "private authored description\n").unwrap();
    let a = Resources::load(&f.0, "Original").unwrap();
    let captured = a.scenario_identity();
    assert!(captured.starts_with("totengine-scenario-dependencies 1\n"));
    assert!(captured.contains("text-labels labels.txt"));
    assert!(captured.contains("text-describe describe.txt"));
    fs::write(&labels, "@LABELS\n2\nB.C.\nA.D.\n; new ignored comment\n").unwrap();
    let b = Resources::load(&f.0, "Original").unwrap();
    assert_eq!(
        a.labels, b.labels,
        "same parsed labels, different input bytes"
    );
    assert_eq!(
        a.identity(),
        b.identity(),
        "legacy checkpoint identity is unchanged"
    );
    assert_ne!(captured, b.scenario_identity());
    assert_eq!(
        a.scenario_identity(),
        captured,
        "captured identities never reread files"
    );
    fs::remove_file(describe).unwrap();
    let c = Resources::load(&f.0, "Original").unwrap();
    assert!(c.scenario_identity().contains("text-describe absent"));
    assert_ne!(c.scenario_identity(), b.scenario_identity());
}

#[test]
fn profile_precedence_case_rules_and_content_identity() {
    let f = Fixture::new();
    fs::write(f.0.join("Original/rUlEs.TxT"), b"@COSMIC\n7\n").unwrap();
    fs::write(f.0.join("Original/Units.GIF"), encoded(ImageFormat::Gif)).unwrap();
    let a = Resources::load(&f.0, "oRiGiNaL").unwrap();
    assert!(a.sources["units"].relative.ends_with("Original/Units.GIF"));
    assert!(a.sources["terrain1"].relative.ends_with("Terrain1.BMP"));
    assert!(a.sources["rules"].relative.ends_with("Original/rUlEs.TxT"));
    assert_eq!(a.rules.section("COSMIC").unwrap().rows[0][0], "7");
    fs::write(f.0.join("Original/units.bmp"), encoded(ImageFormat::Bmp)).unwrap();
    let b = Resources::load(&f.0, "Original").unwrap();
    assert!(b.sources["units"].relative.ends_with("Original/units.bmp"));
    assert_ne!(a.identity(), b.identity());
    assert_eq!(
        b.identity(),
        Resources::load(&f.0, "original").unwrap().identity()
    );
    fs::write(f.0.join("Original/units.bmp"), b"broken preferred BMP").unwrap();
    assert!(Resources::load(&f.0, "Original")
        .err()
        .unwrap()
        .contains("units"));
}

#[test]
fn traversal_missing_and_ambiguous_resources_have_diagnostics() {
    let f = Fixture::new();
    for profile in [
        "",
        ".",
        "..",
        "Original/../Original",
        "/Original",
        "C:/Original",
        "Original//",
        "Orig\ninal",
    ] {
        assert!(Resources::load(&f.0, profile).is_err(), "{profile}");
    }
    // A scenario's folder may bear an accent, as the list of scenarios shows it.
    fs::create_dir(f.0.join("Napoléon")).unwrap();
    assert!(Resources::load(&f.0, "Napoléon").is_ok());
    assert!(Resources::load(&f.0, "Napoleon").is_err());
    fs::remove_file(f.0.join("Cities.BMP")).unwrap();
    assert!(Resources::load(&f.0, "Original")
        .err()
        .unwrap()
        .contains("cities"));
    #[cfg(target_os = "linux")]
    {
        fs::write(f.0.join("CITIES.bmp"), encoded(ImageFormat::Bmp)).unwrap();
        fs::write(f.0.join("cities.BMP"), encoded(ImageFormat::Bmp)).unwrap();
        assert!(Resources::load(&f.0, "Original")
            .err()
            .unwrap()
            .contains("ambiguous"));
        // Two folders that differ in case alone, as two scenarios may: the one that is named, and no guess.
        let folder = tempfile::tempdir().unwrap();
        for name in ["NAPOLEON", "Napoleon"] {
            fs::create_dir(folder.path().join(name)).unwrap();
        }
        for name in ["NAPOLEON", "Napoleon"] {
            let found = folder_in(folder.path(), name).unwrap();
            assert_eq!(found, Some(folder.path().join(name)));
        }
        assert!(folder_in(folder.path(), "napoleon").is_err());
    }
}

#[cfg(unix)]
#[test]
fn symlinks_cannot_escape_selected_installation() {
    use std::os::unix::fs::symlink;
    let f = Fixture::new();
    let other = Fixture::new();
    symlink(other.0.join("Units.BMP"), f.0.join("Original/Units.BMP")).unwrap();
    assert!(Resources::load(&f.0, "Original")
        .err()
        .unwrap()
        .contains("escapes"));
    fs::remove_file(f.0.join("Original/Units.BMP")).unwrap();
    symlink(&other.0, f.0.join("Outside")).unwrap();
    assert!(Resources::load(&f.0, "Outside")
        .err()
        .unwrap()
        .contains("escapes"));
}

/// A picture as a scenario draws it, on its own purple (#878), with colours that must stay.
#[test]
fn crop_leaves_out_the_corner_colour_of_a_keyed_picture() {
    let purple = Rgba([128, 80, 128, 255]);
    let mut sheet = RgbaImage::from_pixel(7, 7, purple);
    for y in 1..6 {
        for x in 1..6 {
            sheet.put_pixel(x, y, Rgba([255, 0, 0, 255]));
        }
    }
    // The key itself, another shade of it in 15-bit colour, the units' purple and magenta.
    sheet.put_pixel(3, 3, purple);
    sheet.put_pixel(4, 3, Rgba([135, 87, 135, 255]));
    sheet.put_pixel(2, 2, Rgba([132, 82, 132, 255]));
    sheet.put_pixel(3, 2, Rgba([255, 7, 255, 255]));
    // One 15-bit step away in each channel: colours of the picture.
    let near = [
        (2, 4, [136, 80, 128]),
        (3, 4, [128, 88, 128]),
        (4, 4, [128, 80, 120]),
    ];
    for (x, y, [r, g, b]) in near {
        sheet.put_pixel(x, y, Rgba([r, g, b, 255]));
    }
    let r = Rect {
        x: 0,
        y: 0,
        w: 7,
        h: 7,
    };
    let keyed = Mask {
        keyed: true,
        ..Default::default()
    };
    let image = crop(&sheet, r, keyed).unwrap();
    for (x, y) in [(0, 0), (6, 6), (3, 3), (4, 3), (2, 2), (3, 2)] {
        assert_eq!(image.get_pixel(x, y)[3], 0, "{x},{y}");
    }
    for (x, y, _) in near {
        assert_eq!(image.get_pixel(x, y)[3], 255, "{x},{y}");
    }
    assert_eq!(image.pixels().filter(|p| p[3] != 0).count(), 25 - 4);
    // On a magenta background the sheet's purple stays, except in a unit picture.
    let mut units = RgbaImage::from_pixel(3, 1, Rgba([255, 0, 255, 255]));
    units.put_pixel(1, 0, purple);
    let small = Rect {
        x: 0,
        y: 0,
        w: 3,
        h: 1,
    };
    assert_eq!(crop(&units, small, keyed).unwrap().get_pixel(1, 0)[3], 255);
    let unit = Mask {
        unit: true,
        ..keyed
    };
    assert_eq!(crop(&units, small, unit).unwrap().get_pixel(1, 0)[3], 0);
    // A picture drawn whole keeps its corner colour and only loses pure magenta.
    let whole = crop(&sheet, r, Mask::default()).unwrap();
    assert_eq!(whole.pixels().filter(|p| p[3] != 0).count(), 49);
    let outside = Rect { x: u32::MAX, ..r };
    assert!(super::crop(&sheet, outside, Mask::default()).is_err());
    let diamond = super::crop(
        &RgbaImage::from_pixel(64, 32, Rgba([0, 200, 0, 255])),
        Rect {
            x: 0,
            y: 0,
            w: 64,
            h: 32,
        },
        Mask {
            diamond: true,
            ..Default::default()
        },
    )
    .unwrap();
    assert_eq!(diamond.pixels().filter(|p| p[3] != 0).count(), 1024);
}

#[test]
fn installed_original_crops_match_retained_browser_measurements() {
    let Some(home) = std::env::var_os("CIVTOT_HOME") else {
        eprintln!("SKIP: CIVTOT_HOME not set");
        return;
    };
    let resources = Resources::load(Path::new(&home), "Original").unwrap();
    let cases = [
        (
            "icons",
            Rect {
                x: 1,
                y: 224,
                w: 20,
                h: 20,
            },
            Mask {
                keyed: true,
                ..Default::default()
            },
            312,
        ),
        (
            "terrain1",
            Rect {
                x: 1,
                y: 67,
                w: 64,
                h: 32,
            },
            Mask {
                keyed: true,
                ..Default::default()
            },
            // The sheet draws past the isometric diamond, and the original keeps that (#878).
            1088,
        ),
        (
            "terrain2",
            Rect {
                x: 1,
                y: 133,
                w: 64,
                h: 32,
            },
            Mask {
                keyed: true,
                ..Default::default()
            },
            947,
        ),
        (
            "units",
            Rect {
                x: 131,
                y: 1,
                w: 64,
                h: 64,
            },
            Mask {
                keyed: true,
                unit: true,
                ..Default::default()
            },
            787,
        ),
        (
            "cities",
            Rect {
                x: 1,
                y: 88,
                w: 64,
                h: 48,
            },
            Mask {
                keyed: true,
                ..Default::default()
            },
            513,
        ),
    ];
    for (key, r, mask, expected) in cases {
        let image = resources.crop(key, r, mask).unwrap();
        assert_eq!(
            image.pixels().filter(|p| p[3] != 0).count(),
            expected,
            "{key}"
        );
        assert_eq!(image.get_pixel(0, 0)[3], 0);
        assert_eq!(
            image
                .pixels()
                .filter(|p| p[3] != 0 && p.0[..3] == [255, 0, 255])
                .count(),
            0
        );
    }
    assert_eq!(resources.sources.len(), 9);
    assert_eq!(resources.sheets["terrain1"].dimensions(), (640, 480));
    assert_eq!(resources.rules.unit_names().len(), 81);
}
/// A scenario file in a subfolder without Rules takes them, the events and the pictures from the folder
/// above; one with Rules of its own, or right under the installation's root, takes nothing.
#[test]
fn a_file_in_a_subfolder_borrows_from_the_folder_above() {
    let f = Fixture::new();
    let put = |path: &str, bytes: &[u8]| {
        let path = f.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    };
    put("Story/Rules.txt", b"@COSMIC\n7\n");
    put("Story/events.TXT", b"@BEGINEVENTS\n@ENDEVENTS\n");
    put("Story/Units.bmp", &encoded(ImageFormat::Bmp));
    put("Original/Cities.bmp", &encoded(ImageFormat::Bmp));
    put("Story/SCN/one.scn", b"one");
    let from = |r: &Resources, key: &str| r.sources.get(key).map(|s| s.relative.clone());
    let (lent, files) = Resources::load_scenario(&f.0, "Story/SCN/one.scn").unwrap();
    assert_eq!(files.lent_by.as_deref(), Some("Story"));
    assert!(files.events.first.is_some() && files.bytes == b"one");
    assert_eq!(from(&lent, "rules").unwrap(), "Story/Rules.txt");
    assert_eq!(from(&lent, "events").unwrap(), "Story/Events.txt");
    assert_eq!(from(&lent, "units").unwrap(), "Story/Units.bmp");
    assert_eq!(from(&lent, "cities").unwrap(), "Original/Cities.bmp");

    // As it was before: the root's Rules and no events.
    let (alone, files) =
        Resources::load_scenario_inputs(&f.0, "Story/SCN/one.scn", None, false).unwrap();
    assert!(files.lent_by.is_none() && files.events.first.is_none());
    assert_eq!(from(&alone, "rules").unwrap(), "Rules.txt");
    assert_ne!(alone.scenario_identity(), lent.scenario_identity());

    // Its own come first, and Rules of its own end the borrowing.
    put("Story/SCN/Units.bmp", &encoded(ImageFormat::Bmp));
    let (own, _) = Resources::load_scenario(&f.0, "Story/SCN/one.scn").unwrap();
    assert_eq!(from(&own, "units").unwrap(), "Story/SCN/Units.bmp");
    put("Story/SCN/Rules.txt", b"@COSMIC\n5\n");
    let (own, files) = Resources::load_scenario(&f.0, "Story/SCN/one.scn").unwrap();
    assert!(files.lent_by.is_none() && files.events.first.is_none());
    assert_eq!(from(&own, "rules").unwrap(), "Story/SCN/Rules.txt");
    put("Bare/two.scn", b"two");
    let (_, files) = Resources::load_scenario(&f.0, "Bare/two.scn").unwrap();
    assert!(files.lent_by.is_none());
}

/// On all maps a scenario has the pictures of its family's folder where it has none of its own, two terrain sheets and a
/// table of terrains for each map, and the maps' names. Without that nothing changes.
#[test]
fn a_game_on_all_maps_has_the_looks_of_each() {
    let f = Fixture::new();
    let put = |path: &str, bytes: &[u8]| {
        let path = f.0.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, bytes).unwrap();
    };
    let picture = |red: u8| {
        let image = RgbaImage::from_pixel(4, 4, Rgba([red, 0, 0, 255]));
        let mut out = Cursor::new(Vec::new());
        let image = DynamicImage::ImageRgba8(image);
        image.write_to(&mut out, ImageFormat::Bmp).unwrap();
        out.into_inner()
    };
    let rules = "@TERRAIN\nDesert, 1,2,\n\n@TERRAIN1\nSea Floor, 1,2,\n\n";
    put("Tale/Rules.txt", rules.as_bytes());
    put("Tale/one.scn", b"one");
    put("Tale/Terrain1.bmp", &picture(1));
    put("Tale/Terrain3.bmp", &picture(3));
    put("Original/Units.bmp", &picture(90));
    for (file, red) in [
        ("Terrain1", 11),
        ("Terrain3", 13),
        ("Terrain4", 14),
        ("Units", 15),
    ] {
        put(&format!("Fantasy/{file}.bmp"), &picture(red));
    }
    put(
        "Fantasy/Game.txt",
        b"@OTHER\nno\n\n@TRANSPORTOPTIONS\nLand\nmap 1\nDeep\n\n@NEXT\n",
    );
    let (first, _) = Resources::load_scenario(&f.0, "Tale/one.scn").unwrap();
    let red = |r: &Resources, key: &str| r.sheets[key].get_pixel(0, 0)[0];
    assert_eq!((red(&first, "terrain1"), red(&first, "units")), (1, 90));
    assert!(first.map_names.is_empty() && !first.sheets.contains_key("terrain3"));

    // A file of the fantasy game has its pictures on one map, too; its own stay, and no terrain sheets are added.
    let mut file = b"CIVILIZE".to_vec();
    file.resize(1000, 0);
    file[982] = 2;
    put("Tale/two.scn", &file);
    let (tale, _) = Resources::load_scenario(&f.0, "Tale/two.scn").unwrap();
    assert_eq!((red(&tale, "terrain1"), red(&tale, "units")), (1, 15));
    assert!(!tale.sheets.contains_key("terrain3"));
    let (older, _) = Resources::load_scenario_inputs(&f.0, "Tale/two.scn", None, true).unwrap();
    assert_eq!(red(&older, "units"), 90);
    assert_ne!(older.identity(), tale.identity());

    let (mut all, _) = Resources::load_scenario(&f.0, "Tale/one.scn").unwrap();
    assert_eq!(all.identity(), first.identity());
    all.on_all_maps(&f.0, "Tale/one.scn", 2, 3).unwrap();
    let sheets = ["terrain1", "terrain3", "terrain4", "units"].map(|key| red(&all, key));
    assert_eq!(sheets, [1, 3, 14, 15]);
    assert_eq!(all.map_names, ["Land", "Map 2", "Deep"]);
    assert_ne!(all.identity(), first.identity());
    // Each map finds its own under the first one's names; the third has none and keeps the first one's.
    let second = all.for_map(1);
    assert_eq!(
        (red(&second, "terrain1"), red(&second, "terrain2")),
        (3, 14)
    );
    assert_eq!(second.rules.base_terrain_names(), ["Sea Floor"]);
    let third = all.for_map(2);
    assert_eq!(red(&third, "terrain1"), 1);
    assert_eq!(third.rules.base_terrain_names(), ["Desert"]);
}

#[test]
fn a_text_too_large_for_a_script_is_left_out() {
    let f = Fixture::new();
    let dir = f.0.join("Scenario");
    fs::create_dir_all(&dir).unwrap();
    let found = || {
        let mut all = engine::scripts::ScriptFiles::default();
        scripts(&f.0, &dir, "", 0, &mut all)
            .map(|()| all.iter().map(|(n, _)| n.to_string()).collect::<Vec<_>>())
    };
    fs::write(dir.join("Notes.txt"), b"small").unwrap();
    let grown = |name: &str, bytes| {
        File::create(dir.join(name))
            .unwrap()
            .set_len(bytes)
            .unwrap();
    };
    grown("Report.txt", MAX_FILE);
    assert_eq!(found().unwrap().len(), 2);
    grown("Report.txt", MAX_FILE + 1);
    let names = found().unwrap();
    assert_eq!(names.len(), 1, "{names:?}");
    assert!(names[0].eq_ignore_ascii_case("Notes.txt"));
    // A script is never left out in silence.
    grown("events.lua", MAX_FILE + 1);
    assert!(found().is_err());
}
