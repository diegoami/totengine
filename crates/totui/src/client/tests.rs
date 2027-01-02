mod asking;
mod audience;
mod bars;
mod battles;
mod by_name;
mod city_window;
mod colours;
mod edition;
mod emissary;
mod facts;
mod front;
mod gallery;
mod great;
mod hand;
mod join;
mod jump;
mod kinds;
mod maps;
mod marks;
mod music;
mod objectives;
mod odds;
mod on_the_ground;
mod options;
mod overview;
mod own_list;
mod packs;
mod panels;
mod pedia;
mod production;
mod replay;
mod reports_and_saves;
mod script_box;
mod seats;
mod ship;
mod sound;
mod start;
mod start_box;
mod ten_windows;
mod told;
mod totpp;
mod valor;
mod versions;
mod warnings;

use super::*;
use std::fs;
use std::sync::atomic::{AtomicU64, Ordering};

// Reproducible fixtures explicitly select a seed; interactive clients are random.
fn seeded_client(home: String, saves: PathBuf) -> Client {
    let mut client = Client::new(home, saves);
    client.seed = "7".into();
    // What these tests know of the others' turns is how ToTEngine's own AI plays; who plays as a rule is asked for in
    // `new_game` and `kinds`.
    client.opponents = AiPolicy::BuiltIn1;
    client
}
fn seeded_fallback(home: String, saves: PathBuf, pack: Option<PathBuf>) -> Client {
    let mut client = Client::with_fallback(home, saves, pack);
    client.seed = "7".into();
    client.opponents = AiPolicy::BuiltIn1;
    client
}

#[test]
fn random_setup_and_quick_start_keep_explicit_games_reproducible() {
    let f = Fixture::new();
    let mut seeds = std::collections::BTreeSet::new();
    for _ in 0..16 {
        let c = Client::new(String::new(), f.0.join("unused"));
        assert!(c.seed.parse::<u32>().is_ok());
        let seed = c.seed.clone();
        c.frame();
        c.frame();
        assert_eq!(c.seed, seed, "refresh cannot reroll setup");
        seeds.insert(seed);
    }
    assert!(
        seeds.len() > 1,
        "interactive starts cannot use a fixed seed"
    );

    let mut quick = f.client();
    quick.seed = "not-a-number".into();
    button(&mut quick, "Quick Start");
    assert!(quick.loaded.is_some(), "{}", quick.status);
    assert!(quick.seed.parse::<u32>().is_ok());
    let mut explicit = f.client();
    explicit.seed = quick.seed.clone();
    button(&mut explicit, "Start game");
    assert_eq!(quick.checkpoint(), explicit.checkpoint());
    assert_eq!(
        quick.tech_name(0),
        "Advance 0",
        "owned rules keep their labels"
    );
    let saved = quick.checkpoint();
    let seed = quick.seed.clone();
    quick.action(Action::NewGame).unwrap();
    key(&mut quick, "Escape");
    assert_eq!(quick.checkpoint(), saved);
    assert_eq!(quick.seed, seed, "cancel keeps the current setup");
    quick.action(Action::NewGame).unwrap();
    key(&mut quick, "Enter");
    assert!(quick.loaded.is_none());
    assert!(quick.seed.parse::<u32>().is_ok());
}

#[test]
fn demo_research_names_preserve_rules_and_old_checkpoint_identity() {
    let root = tempfile::tempdir().unwrap();
    let pack = fallback_pack(root.path());
    let saves = root.path().join("saves");
    let mut c = seeded_fallback(String::new(), saves.clone(), Some(pack.clone()));
    button(&mut c, "Start open demo");
    let before = c.checkpoint().unwrap();
    let names = c.current_choices();
    // This start knows 8, 9 and 11, and native thinning drops 1, 4, 7 and 10.
    let ids: Vec<_> = names.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, [0, 2, 3, 5, 6]);
    assert_eq!(names[0], (0, "Agriculture".into()));
    assert!(names.iter().all(|(_, name)| !name.starts_with("Advance ")));
    assert_eq!(
        c.loaded.as_ref().unwrap().resources.rules.tech_defs()[0].name,
        "Advance 0"
    );
    c.frame();
    assert_eq!(c.checkpoint().unwrap(), before);
    storage::save(&saves, "existing-demo", &before).unwrap();
    let mut restored = Client::with_fallback(String::new(), saves, Some(pack));
    button(&mut restored, "Load");
    edit(&mut restored, "existing-demo");
    key(&mut restored, "Enter");
    assert_eq!(restored.checkpoint().unwrap(), before);
    assert_eq!(restored.current_choices(), names);
    key(&mut restored, "ArrowDown");
    key(&mut restored, "Enter");
    assert!(restored
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::Text{text,..} if text.starts_with("Agriculture · "))));
}

fn fallback_pack(root: &std::path::Path) -> PathBuf {
    let pack = root.join("isotrident");
    fs::create_dir_all(&pack).unwrap();
    let image = image::RgbaImage::from_fn(64, 64, |x, y| {
        image::Rgba([x as u8, y as u8, 120, if x < 4 { 0 } else { 255 }])
    });
    image.save(pack.join("sheet.png")).unwrap();
    let mut sprites = serde_json::Map::new();
    for tag in [
        "desert",
        "plains",
        "grassland",
        "forest",
        "hills",
        "mountains",
        "tundra",
        "arctic",
        "swamp",
        "jungle",
    ] {
        sprites.insert(
            format!("t.l0.{tag}1"),
            serde_json::json!({"sheet":"sheet.png", "rect":[0,0,64,32]}),
        );
    }
    for tag in ["u", "r", "l", "d"] {
        sprites.insert(
            format!("t.l0.coast_cell_{tag}000"),
            serde_json::json!({"sheet":"sheet.png", "rect":[0,0,32,16]}),
        );
    }
    for tag in [
        "city.european_city_0",
        "city.european_city_2",
        "citizen.content_0",
        "specialist.entertainer_0",
        "specialist.taxman_0",
        "specialist.scientist_0",
        "u.settlers_Idle",
        "u.explorer_Idle",
        "u.phalanx_Idle",
    ] {
        sprites.insert(
            tag.into(),
            serde_json::json!({"sheet":"sheet.png", "rect":[0,0,30,30]}),
        );
    }
    fs::write(pack.join("atlas.json"), serde_json::to_vec(&serde_json::json!({"version":1,"upstream":"Freeciv 3.2.7","license":"GPL-2.0-or-later","source":"test fixture","sprites":sprites})).unwrap()).unwrap();
    pack
}

#[test]
fn stock_unit_aliases_render_the_intended_art_instead_of_neutral_markers() {
    let root = tempfile::tempdir().unwrap();
    let pack = fallback_pack(root.path());
    let path = pack.join("atlas.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    for (i, tag) in ["elephants", "stealth_fighter", "stealth_bomber"]
        .iter()
        .enumerate()
    {
        // Distinct opaque swatches identify the actual semantic source selected.
        manifest["sprites"][format!("u.{tag}_Idle")] = serde_json::json!({
            "sheet":"sheet.png", "rect":[10 * (i + 1), 4, 1, 1]
        });
    }
    fs::write(path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    let rules = root.path().join("Rules.txt");
    fs::write(
        &rules,
        "@UNITS\nElephant\nStlth Ftr.\nStlth Bmbr.\nUnmapped unit\n",
    )
    .unwrap();
    let resources = Resources::load_isotrident(&pack, Some(&rules)).unwrap();
    let atlas = Atlas::load(&resources).unwrap();
    let neutral = &atlas.sprites["unit-3"].rgba;
    for i in 0..3 {
        let sprite = &atlas.sprites[&format!("unit-{i}")];
        let center = ((32 * sprite.w + 32) * 4) as usize;
        assert_eq!(
            &sprite.rgba[center..center + 4],
            &[(10 * (i + 1)) as u8, 4, 120, 255]
        );
        assert_ne!(&sprite.rgba, neutral);
    }
}

#[test]
fn fallback_standalone_and_rules_only_reload_without_install() {
    let root = tempfile::tempdir().unwrap();
    let pack = fallback_pack(root.path());
    let mut c = seeded_fallback(String::new(), root.path().join("saves"), Some(pack.clone()));
    button(&mut c, "Start open demo");
    let loaded = c.loaded.as_ref().unwrap_or_else(|| panic!("{}", c.status));
    assert_eq!(loaded.resources.profile, "Open demo + Isotrident");
    assert_eq!(
        loaded.resources.rules.unit_names(),
        ["Pioneers", "Runners", "Guards"]
    );
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::Text{text,..} if text.contains("Open demo / Isotrident"))));
    let checkpoint = loaded.session.checkpoint(&loaded.identity);
    let rules_path = root.path().join("rules.txt");
    fs::write(
        &rules_path,
        include_bytes!("../../data/open-demo-rules.txt"),
    )
    .unwrap();
    let r = Resources::load_isotrident(&pack, Some(&rules_path)).unwrap();
    assert!(
        HumanSession::restore(r.rules.clone(), &r.identity(), &checkpoint).is_err(),
        "different profile must not silently replace gameplay identity"
    );
    let r = Resources::load_isotrident(&pack, None).unwrap();
    assert_eq!(
        HumanSession::restore(r.rules.clone(), &r.identity(), &checkpoint)
            .unwrap()
            .checkpoint(&r.identity()),
        checkpoint
    );
    let c = seeded_fallback(
        rules_path.to_string_lossy().into(),
        root.path().join("saves2"),
        Some(pack.clone()),
    );
    assert!(c
        .load_resources()
        .unwrap()
        .0
        .profile
        .starts_with("ToT rules"));
    let c = seeded_fallback(
        root.path().join("typo").to_string_lossy().into(),
        root.path().join("saves3"),
        Some(pack),
    );
    assert!(
        c.load_resources().is_err(),
        "invalid explicit install must not silently start the demo"
    );
}

#[test]
fn fallback_rejects_invalid_manifest_and_tracks_art_changes() {
    let root = tempfile::tempdir().unwrap();
    let pack = fallback_pack(root.path());
    let first = Resources::load_isotrident(&pack, None).unwrap().identity();
    let path = pack.join("atlas.json");
    let original = fs::read(&path).unwrap();
    let mut manifest: serde_json::Value = serde_json::from_slice(&original).unwrap();
    manifest["sprites"]["u.settlers_Idle"]["rect"] = serde_json::json!([0, 0, 31, 30]);
    fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert_ne!(
        first,
        Resources::load_isotrident(&pack, None).unwrap().identity()
    );
    for rect in [
        serde_json::json!([u32::MAX, 0, 30, 30]),
        serde_json::json!([0, 0, 0, 30]),
        serde_json::json!([0, 0, 65, 30]),
    ] {
        manifest["sprites"]["u.settlers_Idle"]["rect"] = rect;
        fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
        assert!(Resources::load_isotrident(&pack, None).is_err());
    }
    manifest = serde_json::from_slice(&original).unwrap();
    manifest["sprites"]["u.settlers_Idle"]["sheet"] = serde_json::json!("../sheet.png");
    fs::write(&path, serde_json::to_vec(&manifest).unwrap()).unwrap();
    assert!(Resources::load_isotrident(&pack, None).is_err());
}

#[test]
fn installed_isotrident_pack_covers_shared_renderer() {
    let Some(pack) = std::env::var_os("TOTENGINE_ISOTRIDENT_TEST") else {
        return;
    };
    let pack = PathBuf::from(pack);
    let r = Resources::load_isotrident(&pack, None).unwrap();
    let a = Atlas::load(&r).unwrap();
    assert!(r.isotrident.as_ref().unwrap().len() > 300);
    assert_eq!(a.sprites["unit-0"].w, 64);
    for key in [
        "unit-0",
        "unit-1",
        "unit-2",
        "terrain-10-0",
        "city-0",
        "citizen-0",
    ] {
        assert!(a.sprites[key]
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[3] > 0));
        assert!(a.sprites[key]
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[3] == 0));
    }
    if let Some(home) = std::env::var_os("CIVTOT_HOME") {
        let root = PathBuf::from(home).canonicalize().unwrap();
        let path = crate::resources::client_rules_path(&root).unwrap().unwrap();
        let fallback = Resources::load_isotrident(&pack, Some(&path)).unwrap();
        assert_eq!(
            fallback.rules,
            Resources::load(&root, "Original").unwrap().rules
        );
        assert!(Atlas::load(&fallback)
            .unwrap()
            .sprites
            .contains_key("unit-79"));
    }
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_fallback(String::new(), scratch.path().join("saves"), Some(pack));
    button(&mut c, "Start open demo");
    research(&mut c);
    founding(&mut c);
    button(&mut c, "Choose production");
    for _ in 0..80 {
        if c.choice == Some(2) {
            break;
        }
        key(&mut c, "ArrowDown");
    }
    assert_eq!(c.choice, Some(2));
    key(&mut c, "Enter");
    for _ in 0..10 {
        research(&mut c);
        key(&mut c, "Ctrl+n");
        if matches!(c.modal, Some(Modal::Confirm { .. })) {
            key(&mut c, "Enter");
        }
        ready(&mut c);
    }
    research(&mut c);
    let actor = c
        .active
        .expect("normal production must produce a ready guard");
    let before = unit_at(&c, actor);
    key(&mut c, "v");
    let body = c
        .frame()
        .draws
        .iter()
        .find_map(|d| match d {
            Draw::UnitSprite {
                x,
                y,
                w,
                h,
                sprite,
                unit,
                ..
            } if *unit == actor.slot => {
                let s = &c.atlas().unwrap().sprites[sprite];
                let (px, py) = (20..55)
                    .find_map(|py| {
                        (20..44)
                            .find(|&px| s.rgba[(py * 64 + px) * 4 + 3] > 0)
                            .map(|px| (px, py))
                    })
                    .unwrap();
                Some((
                    *x + (px as f64 + 0.5) * *w / 64.,
                    *y + (py as f64 + 0.5) * *h / 64.,
                ))
            }
            _ => None,
        })
        .unwrap();
    click_point(&mut c, body);
    assert_eq!(c.active, Some(actor));
    assert!(c.moving);
    assert_eq!(unit_at(&c, actor).moves_left, before.moves_left);
    key(&mut c, "6");
    let after = unit_at(&c, actor);
    assert_ne!((after.x, after.y), (before.x, before.y));
    assert!(after.moves_left < before.moves_left);
}
pub(super) struct Fixture(PathBuf);
impl Fixture {
    pub(super) fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "tot-client-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(p.join("Original")).unwrap();
        fs::write(
            p.join("Rules.txt"),
            format!(
                "{}\n{}",
                include_str!("../../../engine/tests/fixtures/campaign-rules.txt"),
                include_str!("../../../engine/tests/fixtures/builtin-settings.txt")
            ),
        )
        .unwrap();
        // Opaque pictures: a picture's corner colour is its transparent one (#878), so the
        // colour changes from pixel to pixel and only recurs every 32.
        let img = image::RgbaImage::from_fn(640, 640, |x, y| {
            image::Rgba([(x % 32 * 8) as u8, (y % 32 * 8) as u8, 70, 255])
        });
        for name in crate::resources::ART_NAMES {
            img.save(p.join(format!("{name}.bmp"))).unwrap();
        }
        Self(p)
    }
    pub(super) fn client(&self) -> Client {
        seeded_client(self.0.to_str().unwrap().into(), self.0.join("saves"))
    }
    pub(super) fn saves(&self) -> PathBuf {
        self.0.join("saves")
    }
    pub(super) fn rules_root(&self) -> PathBuf {
        self.0.clone()
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap()
    }
}
fn input(c: &mut Client, i: Input) {
    let id = c.receipts.len() as u64 + 1;
    c.input(c.revision, id, i).unwrap();
}
fn key(c: &mut Client, k: &str) {
    input(c, Input::Key { key: k.into() });
}
/// Clicks the button labelled `label`; a map-screen command that lives in a
/// menu (layout B, #310) is reached the way a player does: click the menu
/// title, then the entry.
fn button(c: &mut Client, label: &str) {
    // The options of a scenario's start box have a page of their own: go where the button is.
    if matches!(&c.modal, Some(Modal::ScenarioStart(choice)) if !choice.seats_open) {
        for page in [brief::Page::Front, brief::Page::Options] {
            if c.buttons().iter().any(|b| b.label.contains(label)) {
                break;
            }
            c.start_box_page(page);
        }
    }
    // So have the settings of the start screen.
    if c.in_gallery() && !c.buttons().iter().any(|b| b.label.contains(label)) {
        button(c, "Options");
    }
    let buttons = c.buttons();
    let b = buttons
        .iter()
        .find(|b| b.label == label)
        .or_else(|| buttons.iter().find(|b| b.label.contains(label)))
        .filter(|b| !matches!(b.action, Action::Menu(_)));
    if let Some(b) = b {
        let (x, y) = (b.x + 3., b.y + 3.);
        input(c, Input::Click { x, y });
        return;
    }
    // The sidebar's production entry is gone with #439: the selected city's
    // picker still opens from the map exactly as that entry did.
    if label == "Choose production" && !c.city_open {
        let city = c
            .city
            .or_else(|| c.view().and_then(|v| v.cities.first().copied()))
            .expect("an own city");
        c.city = Some(city);
        c.action(Action::Production(city)).unwrap();
        return;
    }
    let (m, row) = (0..chrome::MENUS.len())
        .find_map(|m| {
            let items = c.menu_items(m);
            items
                .iter()
                .position(|i| i.label == label)
                .or_else(|| items.iter().position(|i| i.label.contains(label)))
                .map(|row| (m, row))
        })
        .unwrap_or_else(|| panic!("missing button {label}"));
    menu_entry(c, m, row);
}
/// The two pointer inputs that open the selected own city from the map: the
/// original's route, a double-click on its tile. The sidebar "Manage city"
/// button is gone with #439.
fn city_open_inputs(c: &mut Client) -> Vec<Input> {
    let city = c
        .city
        .or_else(|| c.view().and_then(|v| v.cities.first().copied()))
        .expect("an own city");
    c.city = Some(city);
    let (x, y) = c
        .view()
        .unwrap()
        .observation
        .cities
        .iter()
        .find(|e| e.index == city.slot)
        .map(|e| (e.x, e.y))
        .expect("city tile");
    let (ax, ay) = c.anchor();
    c.pan = (
        ax - f64::from(x) * 32. * c.zoom,
        ay - f64::from(y) * 16. * c.zoom,
    );
    let (px, py) = (
        c.pan.0 + f64::from(x) * 32. * c.zoom,
        c.pan.1 + f64::from(y) * 16. * c.zoom - 8.,
    );
    let first = c.receipts.len() as u64 + 1;
    vec![
        Input::Click { x: px, y: py },
        Input::DoubleClick {
            x: px,
            y: py,
            first_click: first,
        },
    ]
}
fn open_city(c: &mut Client) {
    if c.city_open {
        return;
    }
    for i in city_open_inputs(c) {
        input(c, i);
    }
    assert!(c.city_open, "the city window opens: {}", c.status);
}
/// Save Game in the Game menu, which opens over a question that must be answered; no other menu does.
pub(super) fn save_from_menu(c: &mut Client) {
    let menus = c
        .buttons()
        .into_iter()
        .filter(|b| matches!(b.action, Action::Menu(_)));
    assert_eq!(menus.count(), 1, "{}", c.status);
    key(c, "F10");
    assert_eq!(c.menu, Some(0));
    key(c, "ArrowRight");
    assert_eq!(c.menu, Some(0));
    button(c, "Save Game");
    assert!(matches!(c.modal, Some(Modal::Save)), "{}", c.status);
}
/// Opens menu `m` by clicking its title and clicks entry `row`.
fn menu_entry(c: &mut Client, m: usize, row: usize) {
    let find = |c: &Client, a: &dyn Fn(&Action) -> bool| {
        c.buttons()
            .into_iter()
            .find(|b| a(&b.action))
            .map(|b| (b.x + 3., b.y + 3.))
    };
    let (x, y) = find(c, &|a| matches!(a, Action::Menu(n) if *n == m)).expect("menu title");
    input(c, Input::Click { x, y });
    assert_eq!(c.menu, Some(m), "menu {m} did not open: {}", c.status);
    let (x, y) = find(
        c,
        &|a| matches!(a, Action::MenuItem(n, r) if (*n, *r) == (m, row)),
    )
    .expect("menu entry");
    input(c, Input::Click { x, y });
    assert_eq!(c.menu, None);
}
fn edit(c: &mut Client, value: &str) {
    let field = c.entry_meta().unwrap().id;
    input(
        c,
        Input::Edit {
            field,
            value: value.into(),
        },
    );
}
fn research(c: &mut Client) {
    if matches!(
        c.view().and_then(|v| v.decision),
        Some(Decision::Research { .. })
    ) {
        c.required();
        key(c, "ArrowDown");
        key(c, "Enter");
    }
}
fn ready(c: &mut Client) {
    for _ in 0..2000 {
        if c.view().unwrap().phase != Phase::Opponents {
            return;
        }
        let f = c.frame();
        assert_eq!(c.ticks(), f.phase == "Opponents" && f.advancing);
        input(c, Input::Tick);
    }
    panic!("no human turn")
}
pub(super) fn start(c: &mut Client) {
    button(c, "Start game");
    assert!(c.loaded.is_some(), "{}", c.status);
    research(c);
}
/// Plays without the list of events beside the map: what it would tell opens a box, and the map has its full width.
pub(super) fn unlisted(c: &mut Client) {
    c.enhancements.hide_events = true;
}
pub(super) fn founding(c: &mut Client) {
    key(c, "b");
    assert!(matches!(c.modal, Some(Modal::Name)));
    edit(c, "Athena");
    key(c, "Enter");
    assert!(c.status.starts_with("founded"), "{}", c.status);
    // The new city shows its window at once; the tests go on from the map.
    assert!(c.city_open && c.city.is_some(), "{}", c.status);
    if c.modal.is_none() {
        key(c, "Escape");
    }
    c.city_open = false;
}
/// The words on the key of a unit on the inspected square.
fn stack_key(c: &Client, unit: Entity) -> String {
    let keys = c.panel_buttons(&c.view().unwrap()).into_iter();
    let mut own = keys.filter(|k| matches!(k.action, Action::Unit(e) if e == unit));
    own.next().expect("a key for the unit").label
}
/// How many such draws the frame has without those of the top bar, which shows the square under the unit as well.
fn map_count(c: &Client, such: impl Fn(&Draw) -> bool) -> usize {
    let mut bar = Vec::new();
    c.panels_draw(&mut bar, &c.view().unwrap());
    let count = |draws: &[Draw]| draws.iter().filter(|d| such(d)).count();
    count(&c.frame().draws) - count(&bar)
}
/// The tips of the map; those of the top bar are always there.
fn on_the_map(c: &Client) -> Vec<Tip> {
    let tips = c.frame().tips.into_iter();
    tips.filter(|t| t.y >= c.frame_top() && !c.on_the_panel(t.x, t.y))
        .collect()
}
/// What the box with great news says that is open.
fn great_lines(c: &Client) -> &[String] {
    match &c.modal {
        Some(Modal::Great(news)) => &news.lines,
        _ => panic!("no great news: {}", c.status),
    }
}
/// Goes with the arrow keys from the row that is chosen to that at `at`.
fn arrows_to(c: &mut Client, at: usize) {
    let rows = c.current_choices();
    let now = rows.iter().position(|r| Some(r.0) == c.choice);
    let (key_name, times) = match now {
        None => ("ArrowDown", at + 1),
        Some(now) if now <= at => ("ArrowDown", at - now),
        Some(now) => ("ArrowUp", now - at),
    };
    for _ in 0..times {
        key(c, key_name);
    }
    assert_eq!(c.choice, Some(rows[at].0));
}

#[test]
fn dialog_buttons_inside_the_band_range_stay_drawn() {
    let f = Fixture::new();
    let mut c = f.client();
    button(&mut c, "Start game");
    assert!(matches!(c.modal, Some(Modal::Research)), "{}", c.status);
    // "Save game" sits at y=120, inside the band's y range. The
    // band's own-key skip must not apply to a dialog, or the button is
    // invisible and the label-driven routes cannot find it.
    let save = c
        .buttons()
        .into_iter()
        .find(|b| b.label == "Save game")
        .expect("the research dialog offers a pending-choice save");
    assert!(
        save.y >= chrome::MENU_H && save.y < chrome::MENU_H + chrome::BAND_H,
        "the test button must sit inside the band range"
    );
    assert!(c.frame().draws.iter().any(|d| matches!(
        d,
        Draw::Text { text, .. } if text == "Save game"
    )));
}

#[test]
fn shared_ui_plays_ten_rounds_and_resumes_required_choices() {
    let f = Fixture::new();
    let mut c = f.client();
    button(&mut c, "Start game");
    assert!(matches!(c.modal, Some(Modal::Research)));
    button(&mut c, "Save game");
    edit(&mut c, "initial-research");
    key(&mut c, "Enter");
    assert!(f.0.join("saves/initial-research.cth").exists());
    research(&mut c);
    key(&mut c, "b");
    button(&mut c, "Save game");
    edit(&mut c, "pending-name");
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Name)));
    edit(&mut c, "Athena");
    key(&mut c, "Enter");
    let city = c.view().unwrap().cities[0];
    // The new city's window is open; from the map the picker keeps no city's budget.
    assert!(c.city_open, "{}", c.status);
    key(&mut c, "Escape");
    button(&mut c, "Choose production");
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert_eq!(c.status, "prod-set");
    assert_eq!(c.view().unwrap().production_context_city, None);
    let saved = c.checkpoint().unwrap();
    key(&mut c, "Ctrl+s");
    edit(&mut c, "normal");
    key(&mut c, "Enter");
    assert_eq!(storage::load(&c.saves, "normal").unwrap(), saved);
    for _ in 0..10 {
        research(&mut c);
        key(&mut c, "Ctrl+n");
        if matches!(c.modal, Some(Modal::Confirm { .. })) {
            key(&mut c, "Enter");
        }
        ready(&mut c);
        assert_eq!(c.view().unwrap().phase, Phase::Human);
    }
    research(&mut c);
    let advanced = c.checkpoint().unwrap();
    assert_ne!(advanced, saved);
    key(&mut c, "Ctrl+l");
    edit(&mut c, "normal");
    key(&mut c, "Enter");
    assert_eq!(c.checkpoint().unwrap(), saved);
    assert!(!c.city_open, "map picker reload must remain on the map");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "pending-name");
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Name)));
    assert!(c.view().unwrap().cities.is_empty());
    edit(&mut c, "Athena");
    key(&mut c, "Enter");
    assert_eq!(c.view().unwrap().cities[0], city);
    key(&mut c, "Ctrl+l");
    edit(&mut c, "initial-research");
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Research)));
}
#[test]
fn stale_duplicate_focus_and_cancellation_cannot_retarget_a_unit() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let before = c.checkpoint().unwrap();
    let revision = c.revision;
    let id = 9000;
    let event = Input::Key { key: "v".into() };
    c.input(revision, id, event.clone()).unwrap();
    let mode = c.moving;
    c.input(revision, id, event).unwrap();
    assert_eq!(mode, c.moving);
    assert!(c
        .input(revision, 9001, Input::Key { key: "6".into() })
        .is_err());
    assert_eq!(c.checkpoint().unwrap(), before);
    input(&mut c, Input::Focus { focused: false });
    key(&mut c, "6");
    assert_eq!(c.checkpoint().unwrap(), before);
    input(&mut c, Input::Focus { focused: true });
    key(&mut c, "b");
    key(&mut c, "Escape");
    assert_eq!(
        c.checkpoint().unwrap().lines().nth(7),
        before.lines().nth(7)
    );
    let old = c.entry_meta();
    key(&mut c, "b");
    let field = c.entry_meta().unwrap().id;
    key(&mut c, "Escape");
    input(
        &mut c,
        Input::Edit {
            field,
            value: "Late name".into(),
        },
    );
    assert!(c.entry_meta().is_none());
    assert!(old.is_none());
    assert_eq!(
        c.checkpoint().unwrap().lines().nth(7),
        before.lines().nth(7)
    );
}
#[test]
fn invalid_load_and_existing_slot_cannot_destroy_the_running_game() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let before = c.checkpoint().unwrap();
    storage::save(&c.saves, "keep", &before).unwrap();
    assert!(storage::save(&c.saves, "keep", "bad").is_err());
    assert_eq!(storage::load(&c.saves, "keep").unwrap(), before);
    fs::write(c.saves.join("broken.cth"), "truncated").unwrap();
    key(&mut c, "Ctrl+l");
    edit(&mut c, "broken");
    key(&mut c, "Enter");
    assert_eq!(c.checkpoint().unwrap(), before);
    assert!(c.status.contains("unsupported"));
    assert!(storage::load(&c.saves, "../keep").is_err());
    let mut fresh = f.client();
    button(&mut fresh, "Load");
    edit(&mut fresh, "keep");
    key(&mut fresh, "Enter");
    assert_eq!(fresh.checkpoint().unwrap(), before);
}

#[test]
fn city_workspace_edits_commit_close_and_resume_without_retargeting() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let original = c.checkpoint().unwrap();
    open_city(&mut c);
    assert!(c.city_open);
    assert_eq!(original, c.checkpoint().unwrap(), "opening is inert");
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::Text{text,..} if text == "Currently producing:")));
    let current = c.view().unwrap().observation.cities[0].building.unwrap();
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::Text{text,..} if text == &c.item_name(current))));
    let v = c.view().unwrap();
    let k = v.city_citizens[0]
        .radius
        .iter()
        .take(20)
        .position(|t| t.worked)
        .unwrap() as u8;
    for _ in 0..21 {
        if c.city_tile == k {
            break;
        }
        key(&mut c, "ArrowRight");
    }
    let stale = c.revision;
    key(&mut c, " ");
    assert_eq!(c.status, "citizens-set");
    assert_eq!(c.view().unwrap().city_citizens[0].specialists, vec![1]);
    let edited = c.checkpoint().unwrap();
    assert!(c
        .input(stale, 999, Input::Click { x: 500., y: 300. })
        .is_err());
    assert_eq!(edited, c.checkpoint().unwrap());
    button(&mut c, "1: Entertainer");
    assert!(c.status.contains("population five"));
    assert_eq!(edited, c.checkpoint().unwrap());
    button(&mut c, "Choose production");
    key(&mut c, "ArrowDown");
    key(&mut c, "Escape");
    assert_eq!(
        edited,
        c.checkpoint().unwrap(),
        "production cancel is inert"
    );
    key(&mut c, "Escape");
    assert!(!c.city_open);
    assert_eq!(
        edited,
        c.checkpoint().unwrap(),
        "closing keeps immediate edits"
    );
    key(&mut c, "Ctrl+s");
    edit(&mut c, "citizens");
    key(&mut c, "Enter");
    open_city(&mut c);
    button(&mut c, "Arrange the workers");
    assert_ne!(edited, c.checkpoint().unwrap());
    key(&mut c, "Ctrl+l");
    edit(&mut c, "citizens");
    key(&mut c, "Enter");
    assert_eq!(edited, c.checkpoint().unwrap());
    c.city_tile = k;
    key(&mut c, " ");
    assert!(c.view().unwrap().city_citizens[0].specialists.is_empty());
    assert!(c.view().unwrap().city_citizens[0].radius[k as usize].worked);
}

#[test]
#[ignore = "install-backed genuine generated population-five city fixture"]
fn generated_population_five_city_fixture() {
    let home = std::env::var("CIVTOT_HOME").expect("set CIVTOT_HOME");
    let out = PathBuf::from(std::env::var("TOTENGINE_CITIZENS_OUT").expect("set private output"));
    fs::create_dir_all(&out).unwrap();
    let mut c = seeded_client(home, out.clone());
    for _ in 0..3 {
        button(&mut c, "Civilizations");
    }
    for _ in 0..4 {
        button(&mut c, "Difficulty");
    }
    start(&mut c);
    founding(&mut c);
    button(&mut c, "Choose production");
    let id = c
        .current_choices()
        .iter()
        .position(|(id, _)| {
            *id >= 0
                && c.loaded
                    .as_ref()
                    .unwrap()
                    .resources
                    .rules
                    .unit_role(*id as usize)
                    != Some(5)
        })
        .unwrap();
    for _ in 0..id / 12 {
        button(&mut c, "Next page");
    }
    input(
        &mut c,
        Input::Click {
            x: 220.,
            y: 177. + (id % 12) as f64 * 29.,
        },
    );
    key(&mut c, "Enter");
    for _ in 0..250 {
        research(&mut c);
        let v = c.view().unwrap();
        if v.observation
            .cities
            .iter()
            .any(|city| city.owner == v.observation.civ && city.size >= 5)
        {
            fs::write(out.join("mature.cth"), c.checkpoint().unwrap()).unwrap();
            let inputs = c.receipts.values().map(|(_, i)| i).collect::<Vec<_>>();
            fs::write(
                out.join("inputs.json"),
                serde_json::to_string(&inputs).unwrap(),
            )
            .unwrap();
            println!(
                "Generated mature city at turn {}: {:?}",
                v.observation.turn,
                v.observation
                    .cities
                    .iter()
                    .map(|c| (&c.name, c.size))
                    .collect::<Vec<_>>()
            );
            let tile = v.city_citizens[0]
                .radius
                .iter()
                .take(20)
                .position(|t| t.worked)
                .unwrap() as u8;
            open_city(&mut c);
            for _ in 0..21 {
                if c.city_tile == tile {
                    break;
                }
                key(&mut c, "ArrowRight");
            }
            key(&mut c, " ");
            assert_eq!(c.view().unwrap().city_citizens[0].specialists, vec![1]);
            fs::write(out.join("after-entertainer.cth"), c.checkpoint().unwrap()).unwrap();
            button(&mut c, "1: Entertainer");
            assert_eq!(c.view().unwrap().city_citizens[0].specialists, vec![2]);
            fs::write(out.join("after-tax.cth"), c.checkpoint().unwrap()).unwrap();
            button(&mut c, "1: Tax collector");
            assert_eq!(c.view().unwrap().city_citizens[0].specialists, vec![3]);
            fs::write(out.join("after-science.cth"), c.checkpoint().unwrap()).unwrap();
            button(&mut c, "1: Scientist");
            let edited = c.checkpoint().unwrap();
            fs::write(out.join("after-cycle.cth"), &edited).unwrap();
            let save_name = format!("edited{}", storage::nonce().unwrap());
            key(&mut c, "Ctrl+s");
            edit(&mut c, &save_name);
            key(&mut c, "Enter");
            button(&mut c, "Arrange the workers");
            key(&mut c, "Ctrl+l");
            edit(&mut c, &save_name);
            key(&mut c, "Enter");
            assert_eq!(edited, c.checkpoint().unwrap());
            c.city_tile = tile;
            key(&mut c, " ");
            fs::write(out.join("after-resume.cth"), c.checkpoint().unwrap()).unwrap();
            assert!(c.view().unwrap().city_citizens[0].specialists.is_empty());
            let at = v.city_citizens[0].radius[usize::from(tile)]
                .position
                .unwrap();
            fs::write(out.join("route.json"),serde_json::to_string_pretty(&serde_json::json!({"worker_tile":tile,"worker_at":format!("({}, {})",at.0,engine::several_maps::without_map(at.1)),"city_slot":v.cities[0].slot,"mature_turn":v.observation.turn,"population":5})).unwrap()).unwrap();
            return;
        }
        assert_eq!(v.phase, Phase::Human, "{}", c.status);
        key(&mut c, "Ctrl+n");
        if matches!(c.modal, Some(Modal::Confirm { .. })) {
            key(&mut c, "Enter");
        }
        ready(&mut c);
    }
    panic!(
        "generated city did not reach population five: {:?}",
        c.view().unwrap().observation.city_economy
    );
}
#[test]
fn frame_serialization_never_contains_spectator_state_or_replay() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let v = c.view().unwrap();
    let json = serde_json::to_string(&c.frame()).unwrap();
    for forbidden in [
        "totengine-human-orderlog",
        "fingerprint",
        "policy builtin-1",
        "log ",
        "checkpoint",
    ] {
        assert!(!json.contains(forbidden), "{forbidden}");
    }
    assert!(!v.observation.seen.iter().all(Option::is_some));
    let foreign = c
        .loaded
        .as_ref()
        .unwrap()
        .session
        .view()
        .observation
        .units
        .iter()
        .filter(|u| u.owner != v.observation.civ)
        .count();
    assert_eq!(foreign, 0);
    assert!(c.loaded.as_ref().unwrap().atlas.sprites.len() > 50);
}

#[test]
fn viewing_movement_skip_and_partial_checkpoint_resume_use_validated_orders() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let before = c.checkpoint().unwrap();
    assert!(c.moving);
    key(&mut c, "v");
    key(&mut c, "6");
    assert_eq!(c.checkpoint().unwrap(), before);
    key(&mut c, "v");
    let v = c.view().unwrap();
    let unit = c.active.unwrap();
    let u = v
        .observation
        .units
        .iter()
        .find(|u| u.index == unit.slot)
        .unwrap();
    let directions = [
        ("6", 2, 0),
        ("4", -2, 0),
        ("8", 0, -2),
        ("2", 0, 2),
        ("9", 1, -1),
        ("7", -1, -1),
        ("3", 1, 1),
        ("1", -1, 1),
    ];
    let direction = directions
        .iter()
        .find(|(_, dx, dy)| {
            let (x, y) = (i32::from(u.x) + dx, i32::from(u.y) + dy);
            x >= 0
                && y >= 0
                && x < i32::from(v.observation.w2)
                && y < i32::from(v.observation.h)
                && v.observation.seen
                    [(y as usize) * (usize::from(v.observation.w2) / 2) + x as usize / 2]
                    .is_some_and(|t| t.terrain != 10)
        })
        .unwrap()
        .0;
    key(&mut c, direction);
    assert_ne!(c.checkpoint().unwrap(), before);
    assert_eq!(c.status, "moved");
    key(&mut c, " ");
    assert_eq!(c.status, "skipped");
    assert_eq!(
        c.view()
            .unwrap()
            .observation
            .units
            .iter()
            .find(|u| u.index == unit.slot)
            .unwrap()
            .moves_left,
        0
    );
    key(&mut c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(&mut c, "Enter");
    }
    assert_eq!(c.view().unwrap().phase, Phase::Opponents);
    let l = c.loaded.as_ref().unwrap();
    let text = l.session.checkpoint(&l.identity);
    storage::save(&c.saves, "partial", &text).unwrap();
    key(&mut c, "Ctrl+l");
    edit(&mut c, "partial");
    key(&mut c, "Enter");
    assert!(!c.advancing);
    let paused = c.checkpoint().unwrap();
    input(&mut c, Input::Tick);
    assert_eq!(c.checkpoint().unwrap(), paused);
    button(&mut c, "Continue opponents");
    ready(&mut c);
    assert_eq!(c.view().unwrap().phase, Phase::Human);
}

/// #561: Sleep and Fortify through the original keys and Orders menu, the
/// rotation skipping standing orders, "Clear orders." on explicit
/// activation, Fortifying becoming Fortified at the next turn, and the
/// orders surviving a checkpoint reload.
#[test]
fn standing_orders_leave_the_rotation_and_clear_on_activation() {
    use engine::unit_orders::{FORTIFIED, FORTIFYING, NONE, SENTRY};
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let unit = c.active.expect("a ready unit");
    let orders = |c: &Client| {
        c.view()
            .unwrap()
            .observation
            .unit_orders
            .iter()
            .find(|&&(i, _)| i == unit.slot)
            .map(|&(_, o)| o)
    };
    let settler = c.active_is_settler();
    key(&mut c, "s");
    assert_eq!(c.status, "sentried");
    assert_eq!(orders(&c), Some(SENTRY));
    assert!(
        !(c.moving && c.active == Some(unit)),
        "a sleeping unit leaves the rotation"
    );
    c.action(Action::Unit(unit)).unwrap();
    assert_eq!(orders(&c), Some(NONE), "activation clears the order");
    assert!(c.moving && c.active == Some(unit));
    if settler {
        // A Settlers unit's F is Build Fortress (#560), which needs
        // Construction; Orders > Fortify still fortifies it.
        let before = c.checkpoint().unwrap();
        let err = c.key("f").unwrap_err();
        assert!(err.contains("Construction"), "{err}");
        assert_eq!(c.checkpoint().unwrap(), before);
        // The menu now also lists Build Fortress, so pick Fortify exactly.
        let (m, row) = (0..chrome::MENUS.len())
            .find_map(|m| {
                c.menu_items(m)
                    .iter()
                    .position(|i| i.label == "Fortify")
                    .map(|row| (m, row))
            })
            .unwrap();
        menu_entry(&mut c, m, row);
    } else {
        key(&mut c, "f");
    }
    assert_eq!(c.status, "fortified");
    assert_eq!(orders(&c), Some(FORTIFYING));
    let moves = |c: &Client| {
        c.view()
            .unwrap()
            .observation
            .units
            .iter()
            .find(|u| u.index == unit.slot)
            .unwrap()
            .moves_left
    };
    assert_eq!(moves(&c), 0, "Fortify spends the unit's movement");
    key(&mut c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(&mut c, "Enter");
    }
    ready(&mut c);
    research(&mut c);
    assert_eq!(
        orders(&c),
        Some(FORTIFIED),
        "Fortified at the owner's next turn"
    );
    assert!(moves(&c) > 0);
    assert!(
        !(c.moving && c.active == Some(unit)),
        "a fortified unit leaves the rotation"
    );
    let l = c.loaded.as_ref().unwrap();
    let text = l.session.checkpoint(&l.identity);
    storage::save(&c.saves, "fortified", &text).unwrap();
    key(&mut c, "Ctrl+l");
    edit(&mut c, "fortified");
    key(&mut c, "Enter");
    assert_eq!(orders(&c), Some(FORTIFIED), "orders survive the reload");
}

/// The question names those that go down with a ship at sea, and the answer takes them.
#[test]
fn disbanding_a_ship_at_sea_says_what_goes_down_with_it() {
    let f = ship_fixture();
    let mut c = f.client();
    start(&mut c);
    let ship = (3, None, (0, 0), false);
    let (_, units) = sea_scene(
        &mut c,
        &[],
        &[ship, (0, None, (0, 0), true), (4, None, (0, 0), false)],
    );
    c.active = Some(units[0]);
    key(&mut c, "Shift+d");
    match &c.modal {
        Some(Modal::Confirm { label, .. }) => {
            let end = "? The 2 other units on its square go down with it.";
            assert!(label.ends_with(end), "{label}");
        }
        _ => panic!("Disband must ask first"),
    }
    key(&mut c, "Enter");
    let left = c.view().unwrap().units;
    assert!(units.iter().all(|u| !left.contains(u)), "{left:?}");
    for (others, asks) in [
        (0, "Really disband Trireme?"),
        (
            1,
            "Really disband Trireme? The other unit on its square goes down with it.",
        ),
    ] {
        assert_eq!(super::disband_question("Trireme", others), asks);
    }
}

/// #561: Disband asks first (Game.txt @DISBAND) and cancelling leaves the
/// game untouched; Set Home City outside a city goes home by Go To, which a
/// unit without a home city cannot.
#[test]
fn disband_asks_first_and_home_city_needs_a_city() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let unit = c.active.expect("a ready unit");
    let before = c.checkpoint().unwrap();
    key(&mut c, "Shift+d");
    match &c.modal {
        Some(Modal::Confirm {
            command: Command::Disband { unit: u },
            label,
            ..
        }) => {
            assert_eq!(*u, unit);
            assert!(label.starts_with("Really disband "), "{label}");
        }
        _ => panic!("Disband must ask first"),
    }
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    assert_eq!(c.checkpoint().unwrap(), before, "cancel is inert");
    // Outside a city H runs the original's go-home (`0x4a3a6f`, #564): the
    // nearest own city on the unit's landmass. A new game has none, and the
    // original then does nothing, silently.
    c.key("h").unwrap();
    assert_eq!(c.status, "no-refuge");
    assert_eq!(c.active, Some(unit), "the unit is still the active one");
    key(&mut c, "Shift+d");
    key(&mut c, "Enter");
    let v = c.view().unwrap();
    assert!(!v.units.contains(&unit));
    // It was the only Settlers unit and there is no city: the civilization is destroyed.
    assert_eq!(
        v.ending.map(|e| e.cause),
        Some(engine::victory::Cause::Defeat)
    );
}

/// #560: a Settlers unit's terrain job from the original keys, out of the
/// rotation while it works, completed by later turn starts, visible in the
/// observation's improvement byte and kept across a checkpoint reload.
#[test]
fn settlers_terrain_job_completes_over_turns_in_both_clients() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let unit = c.active.expect("a ready unit");
    assert!(
        c.active_is_settler(),
        "a generated start begins with Settlers"
    );
    let at = |c: &Client| {
        let v = c.view().unwrap();
        let u = v
            .observation
            .units
            .iter()
            .find(|u| u.index == unit.slot)
            .unwrap();
        usize::from(u.y) * (usize::from(v.observation.w2) / 2) + usize::from(u.x) / 2
    };
    let orders = |c: &Client| {
        c.view()
            .unwrap()
            .observation
            .unit_orders
            .iter()
            .find(|&&(i, _)| i == unit.slot)
            .map(|&(_, o)| o)
    };
    let tile = at(&c);
    let before = c.view().unwrap().observation.improvements[tile];
    // Whichever of road, mine or irrigation the start tile allows.
    let (job, bit) = [("r", 5u8, 0x10u8), ("m", 7, 0x08), ("i", 6, 0x04)]
        .into_iter()
        .find_map(|(key, job, bit)| c.key(key).ok().map(|_| (job, bit)))
        .expect("some terrain job is legal on the start tile");
    assert_eq!(c.status, "job-started");
    if orders(&c) == Some(job) {
        assert!(
            !(c.moving && c.active == Some(unit)),
            "a working unit leaves the rotation"
        );
    }
    for _ in 0..25 {
        if orders(&c) != Some(job) {
            break;
        }
        key(&mut c, "Ctrl+n");
        if matches!(c.modal, Some(Modal::Confirm { .. })) {
            key(&mut c, "Enter");
        }
        ready(&mut c);
        research(&mut c);
    }
    assert_eq!(
        orders(&c),
        Some(engine::unit_orders::NONE),
        "the job completes"
    );
    let after = c.view().unwrap().observation.improvements[tile];
    assert_eq!(after & bit, bit, "{before:#x} -> {after:#x}");
    let l = c.loaded.as_ref().unwrap();
    let text = l.session.checkpoint(&l.identity);
    storage::save(&c.saves, "worked", &text).unwrap();
    key(&mut c, "Ctrl+l");
    edit(&mut c, "worked");
    key(&mut c, "Enter");
    assert_eq!(c.view().unwrap().observation.improvements[tile], after);
}

/// #565: a generated world wraps east-west; the Viewing cursor steps across
/// the seam, a click on a seam copy names the real tile, and the map draws
/// both edges' tiles next to each other.
#[test]
fn generated_worlds_wrap_at_the_seam() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let o = c.view().unwrap().observation.clone();
    assert!(o.wraps, "generated games are not flat");
    let w2 = o.w2;
    key(&mut c, "v");
    assert!(!c.moving);
    c.inspect = Some((0, 2));
    key(&mut c, "4");
    assert_eq!(c.inspect, Some((w2 - 2, 2)), "{}", c.status);
    key(&mut c, "6");
    assert_eq!(c.inspect, Some((0, 2)));
    assert_eq!(o.wrap_x(-1), i32::from(w2) - 1);
    assert_eq!(o.wrap_x(i32::from(w2)), 0);
    // Each map point has a copy one world width to each side.
    let copies = c.copies(&o, 100.);
    assert_eq!(copies.len(), 3);
    assert!((copies[2] - copies[1] - f64::from(w2) * 32. * c.zoom).abs() < 1e-9);
}

/// #562: a Go To to a tile (the opt-in pick, or the original's map drag
/// later) walks the unit there over turns and leaves the rotation while it
/// does; G with no city to list is inert.
#[test]
fn go_to_picks_a_destination_and_walks_over_turns() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let unit = c.active.expect("a ready unit");
    let before = c.checkpoint().unwrap();
    // G is the original's city list; with no city to list it says so (the
    // original cancels silently) and changes nothing.
    key(&mut c, "g");
    assert!(c.modal.is_none() && c.goto_pick.is_none(), "{}", c.status);
    assert_eq!(c.status, "No city for this unit to go to.");
    // The opt-in tile pick (the list's "Pick on map") still cancels cleanly.
    c.goto_pick = Some(unit);
    key(&mut c, "Escape");
    assert!(c.goto_pick.is_none());
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "cancelled picking is inert"
    );
    let pos = |c: &Client| {
        let v = c.view().unwrap();
        let u = v
            .observation
            .units
            .iter()
            .find(|u| u.index == unit.slot)
            .unwrap();
        (u.x, u.y)
    };
    let known_land = |c: &Client| {
        let (ux, uy) = pos(c);
        let v = c.view().unwrap();
        let o = &v.observation;
        let mut known: Vec<((u16, u16), i32)> = (0..o.seen.len())
            .filter_map(|i| {
                let t = o.seen[i]?;
                let y = (i / (usize::from(o.w2) / 2)) as u16;
                let x = ((i % (usize::from(o.w2) / 2)) * 2) as u16 + (y & 1);
                let d = (x as i32 - ux as i32).abs() + (y as i32 - uy as i32).abs();
                (t.terrain != 10 && d > 0).then_some(((x, y), d))
            })
            .collect();
        known.sort_by_key(|&(at, d)| (std::cmp::Reverse(d), at));
        known
    };
    // The start shows only the unit's neighbours: step onto one and end the
    // turn, so known land two steps away needs more than one turn.
    let first = known_land(&c)
        .iter()
        .map(|&(at, _)| at)
        .find(|&to| c.order(Command::Move { unit, to }).is_ok())
        .expect("a neighbouring land tile");
    assert_eq!(pos(&c), first);
    key(&mut c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(&mut c, "Enter");
    }
    ready(&mut c);
    research(&mut c);
    let known = known_land(&c);
    // The farthest known land tile with a known route.
    let target = known
        .iter()
        .map(|&(at, _)| at)
        .find(|&to| c.order(Command::GoTo { unit, to }).is_ok())
        .expect("some known land tile has a route");
    assert_eq!(c.status, "goto-set");
    let orders = |c: &Client| {
        c.view()
            .unwrap()
            .observation
            .unit_orders
            .iter()
            .find(|&&(i, _)| i == unit.slot)
            .map(|&(_, o)| o)
    };
    // #621: a checkpoint taken part-way restores the Go To, which walks on.
    assert_ne!(pos(&c), target, "the walk takes more than this turn");
    assert_eq!(orders(&c), Some(engine::goto::GOTO), "still under way");
    let before = c.checkpoint().unwrap();
    let l = c.loaded.as_ref().unwrap();
    let text = l.session.checkpoint(&l.identity);
    storage::save(&c.saves, "under-way", &text).unwrap();
    key(&mut c, "Ctrl+l");
    edit(&mut c, "under-way");
    key(&mut c, "Enter");
    assert_eq!(c.checkpoint().unwrap(), before, "the reload is exact");
    assert_eq!(orders(&c), Some(engine::goto::GOTO));
    for _ in 0..8 {
        if pos(&c) == target {
            break;
        }
        key(&mut c, "Ctrl+n");
        if matches!(c.modal, Some(Modal::Confirm { .. })) {
            key(&mut c, "Enter");
        }
        ready(&mut c);
        research(&mut c);
    }
    assert_eq!(pos(&c), target, "the unit arrives");
    assert_eq!(
        orders(&c),
        Some(engine::unit_orders::NONE),
        "arrival clears Go To"
    );
}

/// #623: the original's map drag (Shift held at the left press, released
/// over a tile) is a Go To to the released tile with one step at once. Outside
/// Moving Units mode, or off the map, it is an ordinary click at the release.
/// The original's left press (`0x40deb9`): Shift enters the map drag at once,
/// otherwise a 400 ms hold does (timer `0x40de0d`), and never the second
/// press of a double click.
#[test]
fn a_shift_press_or_a_400_ms_hold_is_the_map_drag() {
    assert_eq!(MAP_DRAG_HOLD_MS, 400);
    assert!(map_drag_press(true, 0, 1));
    assert!(map_drag_press(false, 400, 1));
    assert!(map_drag_press(false, 5_000, 0));
    assert!(!map_drag_press(false, 399, 1));
    assert!(!map_drag_press(false, 0, 1));
    assert!(!map_drag_press(true, 900, 2));
    assert!(!map_drag_press(false, 900, 2));
}

#[test]
fn shift_drag_sends_the_selected_unit_to_the_released_tile() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let unit = c.active.expect("a ready unit");
    let pos = |c: &Client| {
        let v = c.view().unwrap();
        let u = v
            .observation
            .units
            .iter()
            .find(|u| u.index == unit.slot)
            .unwrap();
        (u.x, u.y)
    };
    let orders = |c: &Client| {
        c.view()
            .unwrap()
            .observation
            .unit_orders
            .iter()
            .find(|&&(i, _)| i == unit.slot)
            .map(|&(_, o)| o)
    };
    let known_land = |c: &Client| {
        let (ux, uy) = pos(c);
        let v = c.view().unwrap();
        let o = &v.observation;
        let mut known: Vec<((u16, u16), i32)> = (0..o.seen.len())
            .filter_map(|i| {
                let t = o.seen[i]?;
                let y = (i / (usize::from(o.w2) / 2)) as u16;
                let x = ((i % (usize::from(o.w2) / 2)) * 2) as u16 + (y & 1);
                let d = (x as i32 - ux as i32).abs() + (y as i32 - uy as i32).abs();
                (t.terrain != 10 && d > 0).then_some(((x, y), d))
            })
            .collect();
        known.sort_by_key(|&(at, d)| (std::cmp::Reverse(d), at));
        known
    };
    // The pixel that centres tile `at` on the map anchor.
    let pixel = |c: &mut Client, at: (u16, u16)| {
        let (ax, ay) = c.anchor();
        c.pan = (
            ax - f64::from(at.0) * 32. * c.zoom,
            ay - f64::from(at.1) * 16. * c.zoom,
        );
        (ax, ay)
    };
    // Reveal land more than one step away: step onto a neighbour, next turn.
    let first = known_land(&c)
        .iter()
        .map(|&(at, _)| at)
        .find(|&to| c.order(Command::Move { unit, to }).is_ok())
        .expect("a neighbouring land tile");
    assert_eq!(pos(&c), first);
    key(&mut c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(&mut c, "Enter");
    }
    ready(&mut c);
    research(&mut c);
    assert_eq!(c.active, Some(unit));
    let start_at = pos(&c);
    let targets: Vec<(u16, u16)> = known_land(&c).iter().map(|&(at, _)| at).collect();
    let far = *targets.first().expect("known land");

    // Viewing mode: a drag is a plain click (it inspects the tile).
    c.moving = false;
    let (px, py) = pixel(&mut c, far);
    let id = c.receipts.len() as u64 + 1;
    c.input(c.revision, id, Input::Drag { x: px, y: py })
        .unwrap();
    assert_eq!(c.inspect, Some(far), "{}", c.status);
    assert_eq!(pos(&c), start_at);
    assert_ne!(orders(&c), Some(engine::goto::GOTO));

    // Game Options, mouse movement off (#610): a drag and a click on the
    // neighbouring tile only inspect.
    c.moving = true;
    c.options.mouse_move = false;
    let id = c.receipts.len() as u64 + 1;
    c.input(c.revision, id, Input::Drag { x: px, y: py })
        .unwrap();
    assert_eq!(pos(&c), start_at, "{}", c.status);
    let near = known_land(&c)
        .iter()
        .rev()
        .map(|&(at, _)| at)
        .next()
        .expect("a neighbouring tile");
    let (nx, ny) = pixel(&mut c, near);
    input(&mut c, Input::Click { x: nx, y: ny });
    assert_eq!(pos(&c), start_at, "{}", c.status);
    c.options.mouse_move = true;

    // Off the map a drag is a click on whatever it lands on: a menu title.
    let title = c
        .buttons()
        .into_iter()
        .find(|b| matches!(b.action, Action::Menu(_)))
        .expect("a menu title");
    let id = c.receipts.len() as u64 + 1;
    c.input(
        c.revision,
        id,
        Input::Drag {
            x: title.x + 3.,
            y: title.y + 3.,
        },
    )
    .unwrap();
    assert!(c.menu.is_some(), "a drag released on a menu title opens it");
    key(&mut c, "Escape");
    assert!(c.menu.is_none());

    // Moving mode, released on the unit's own tile: nowhere to walk, so a
    // plain click (a slow click on the unit is no refused Go To).
    c.moving = true;
    let (px, py) = pixel(&mut c, start_at);
    let id = c.receipts.len() as u64 + 1;
    c.input(c.revision, id, Input::Drag { x: px, y: py })
        .unwrap();
    assert_eq!(pos(&c), start_at);
    assert_ne!(orders(&c), Some(engine::goto::GOTO));
    assert!(c.status.starts_with("Unit activated."), "{}", c.status);

    // Moving mode: the released tile is the destination, with one step now.
    c.moving = true;
    let mut sent = None;
    for &at in &targets {
        let (px, py) = pixel(&mut c, at);
        let id = c.receipts.len() as u64 + 1;
        if c.input(c.revision, id, Input::Drag { x: px, y: py })
            .is_ok()
            && c.status == "goto-set"
        {
            sent = Some(at);
            break;
        }
        c.moving = true;
    }
    let target = sent.expect("some known land tile has a route");
    assert_ne!(pos(&c), start_at, "the drag steps at once");
    assert_ne!(pos(&c), target, "the walk takes more than this turn");
    assert_eq!(orders(&c), Some(engine::goto::GOTO), "still under way");
    assert_eq!(c.inspect, Some(target));
    for _ in 0..8 {
        if pos(&c) == target {
            break;
        }
        key(&mut c, "Ctrl+n");
        if matches!(c.modal, Some(Modal::Confirm { .. })) {
            key(&mut c, "Enter");
        }
        ready(&mut c);
        research(&mut c);
    }
    assert_eq!(pos(&c), target, "the unit arrives");
}

/// Recorded UI input from a generated Original game; no injected world state.
/// It is automation evidence, not owner-play acceptance.
#[test]
#[ignore = "install-backed generated land encounter input route"]
fn generated_land_encounter_through_shared_ui() {
    use engine::player::OrderResult;
    let home = std::env::var("CIVTOT_HOME").expect("set CIVTOT_HOME");
    let out =
        PathBuf::from(std::env::var("TOTENGINE_ENCOUNTER_OUT").expect("set private output folder"));
    fs::create_dir_all(&out).unwrap();
    #[derive(Deserialize)]
    struct RecordedInput {
        input: Input,
        actor: Option<(usize, u32)>,
    }
    let inputs: Vec<RecordedInput> = serde_json::from_str(include_str!(
        "../../../../docs/evidence/client-input-route-v3.json"
    ))
    .unwrap();
    let mut c = seeded_client(home, out.clone());
    let mut battle = false;
    let mut capture = false;
    let mut direction = String::new();
    for record in inputs {
        let mut i = record.input;
        if let Some((slot, id)) = record.actor {
            let actor = Entity { slot, id };
            assert!(
                c.view().unwrap().units.contains(&actor),
                "recorded actor must still exist"
            );
            for _ in 0..c.view().unwrap().units.len() + 1 {
                if c.active == Some(actor) {
                    break;
                }
                key(&mut c, "w");
            }
            assert_eq!(c.active, Some(actor));
            if !c.moving {
                key(&mut c, "v");
            }
        }
        // Field tokens are presentation epochs; bind typing to the current field.
        if let Input::Edit { field, .. } = &mut i {
            *field = c.entry_meta().expect("recorded edit needs a field").id;
        }
        let before = c.checkpoint();
        if let Input::Key { key } = &i {
            if key.chars().all(|v| v.is_ascii_digit()) {
                direction = key.clone();
            }
        }
        let pending = if let Some(Modal::Confirm { command, .. }) = &c.modal {
            Some(*command)
        } else {
            None
        };
        let active = c.active;
        input(&mut c, i);
        let after = c.checkpoint();
        if before != after {
            let Some(before) = before else { continue };
            let result = c.view().unwrap().observation.last_result;
            let name = match result {
                Some(OrderResult::Attacked { .. }) if !battle => {
                    battle = true;
                    Some("battle")
                }
                Some(OrderResult::Occupied { .. }) if !capture => {
                    capture = true;
                    Some("capture")
                }
                _ => None,
            };
            if let Some(name) = name {
                fs::write(out.join(format!("before-{name}.cth")), before).unwrap();
                fs::write(out.join(format!("after-{name}.cth")), after.unwrap()).unwrap();
                let actor = active.unwrap();
                fs::write(out.join(format!("{name}.json")),serde_json::to_string_pretty(&serde_json::json!({"actor":actor.slot,"direction":direction,"command":format!("{pending:?}"),"result":format!("{result:?}")})).unwrap()).unwrap();
            }
        }
    }
    eprintln!("route final: {}", c.status);
    fs::write(out.join("last.cth"), c.checkpoint().unwrap()).unwrap();
    assert!(battle, "no ground battle in recorded input route");
    assert!(capture, "no city occupation in recorded input route");
    fs::write(out.join("last.cth"), c.checkpoint().unwrap()).unwrap();
    let v = c.view().unwrap();
    println!(
        "Own cities: {:?}",
        v.observation
            .cities
            .iter()
            .filter(|city| city.owner == v.observation.civ)
            .map(|city| (&city.name, city.size))
            .collect::<Vec<_>>()
    );
    println!(
        "Generated route completed at turn {}: {out:?}",
        c.view().unwrap().observation.turn
    );
}

#[test]
fn city_population_follows_the_original_people_table() {
    assert_eq!(style::city_population(0), 0);
    assert_eq!(style::city_population(1), 10_000);
    // The captured Original/Ph_Auto2.SAV Madrid is size 2 and shows 30,000.
    assert_eq!(style::city_population(2), 30_000);
    assert_eq!(style::city_population(3), 60_000);
    assert_eq!(style::city_population(5), 150_000);
}

#[test]
fn city_population_matches_the_native_text_at_every_size() {
    let mut sizes = 0;
    for line in include_str!("../../../../docs/evidence/population-text-vectors.txt").lines() {
        let fields: Vec<_> = line.split_whitespace().collect();
        if fields[0] != "city" {
            continue;
        }
        let size: u16 = fields[1].parse().unwrap();
        if size == 0 {
            continue;
        }
        assert_eq!(
            chrome::group_digits(style::city_population(size)),
            fields[3],
            "size {size}"
        );
        sizes += 1;
    }
    assert_eq!(sizes, 127);
}

#[test]
fn installed_ph_auto2_size_two_city_reports_thirty_thousand_people() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let f = Fixture::new();
    let mut c = Client::new(home, f.0.join("ph-auto2-saves"));
    c.pick_scenario("Original/Ph_Auto2.SAV").unwrap();
    let Some(Modal::ScenarioStart(choice)) = c.modal.clone() else {
        panic!("preflight");
    };
    c.start_scenario(&choice).unwrap();
    c.modal = None;
    ready(&mut c);
    let texts = c
        .frame()
        .draws
        .into_iter()
        .filter_map(|d| match d {
            Draw::Text { text, .. } => Some(text),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(
        texts.iter().any(|t| t == "30,000 People"),
        "Madrid is size 2 and shows 30,000 in the capture; frame: {texts:?}"
    );
}

#[test]
fn every_ui_tile_key_exists_in_the_loaded_atlas() {
    fn tile_keys(c: &Client) -> Vec<String> {
        let mut keys = c
            .frame()
            .draws
            .into_iter()
            .filter_map(|d| match d {
                Draw::Tile { sprite, .. } => Some(sprite),
                _ => None,
            })
            .collect::<Vec<_>>();
        keys.sort();
        keys.dedup();
        keys
    }
    // Original profile, including a dialog over the map.
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    key(&mut c, "F6");
    let atlas = c.atlas().expect("loaded atlas");
    for key in tile_keys(&c) {
        assert!(
            atlas.sprites.contains_key(&key),
            "Original atlas misses {key}"
        );
    }
    key(&mut c, "Escape");
    // Open demo / Isotrident fallback: the frame and dialogs must be paintable.
    let root = tempfile::tempdir().unwrap();
    let pack = fallback_pack(root.path());
    let mut d = seeded_fallback(String::new(), root.path().join("saves"), Some(pack));
    button(&mut d, "Start open demo");
    research(&mut d);
    key(&mut d, "F6");
    let atlas = d.atlas().expect("loaded fallback atlas");
    for key in tile_keys(&d) {
        assert!(
            atlas.sprites.contains_key(&key),
            "Isotrident atlas misses {key}"
        );
    }
}

#[test]
fn installed_atlas_matches_retained_numeric_manifest() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let resources = Resources::load(Path::new(&home), "Original").unwrap();
    let atlas = Atlas::load(&resources).unwrap();
    let sprites = atlas.sprites.iter().map(|(name,s)| {
        let opaque=s.rgba.as_chunks::<4>().0.iter().filter(|p| p[3] != 0).count();
        let hash=s.rgba.iter().fold(0xcbf2_9ce4_8422_2325u64,|h,b|(h^u64::from(*b)).wrapping_mul(0x100_0000_01b3));
        serde_json::json!({"name":name,"width":s.w,"height":s.h,"nontransparent":opaque,"rgba_fnv64":format!("{hash:016x}")})
    }).collect::<Vec<_>>();
    let measured = serde_json::json!({"resource_identity":resources.identity(),"sprites":sprites});
    if let Ok(out) = std::env::var("TOTENGINE_ATLAS_MANIFEST_OUT") {
        fs::write(out, serde_json::to_string_pretty(&measured).unwrap() + "\n").unwrap();
    }
    let expected: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../docs/evidence/client-atlas-v14.json"
    ))
    .unwrap();
    // Different owned installs remain supported; this evidence binds the reference install.
    if measured["resource_identity"] == expected["resource_identity"] {
        assert_eq!(measured, expected);
    }
    assert_eq!(
        atlas.sprites.len(),
        469 + resources.rules.unit_names().len().min(80)
    );
}

#[test]
fn installed_original_dependency_capture_builds_the_same_shared_atlas() {
    let Some(home) = std::env::var_os("CIVTOT_HOME") else {
        return;
    };
    let capture = crate::resources::original::OriginalCapture::capture(
        Path::new(&home),
        "Original/Ph_Auto2.SAV",
    )
    .unwrap();
    let current = Atlas::load(&Resources::load(Path::new(&home), "Original").unwrap()).unwrap();
    let captured = Atlas::load(capture.resources()).unwrap();
    assert_eq!(captured.sprites.len(), current.sprites.len());
    for (name, sprite) in &captured.sprites {
        let original = &current.sprites[name];
        assert_eq!(
            (sprite.w, sprite.h, &sprite.rgba),
            (original.w, original.h, &original.rgba)
        );
    }
    if let Ok(out) = std::env::var("TOTENGINE_ORIGINAL_ATLAS_EVIDENCE") {
        fs::write(out, serde_json::to_string_pretty(&serde_json::json!({"sprite_count":captured.sprites.len(),"same_as_existing_original_atlas":true})).unwrap()+"\n").unwrap();
    }
}

#[test]
fn production_draft_budget_and_city_lifecycle_resume_without_double_penalty() {
    let f = Fixture::new();
    let file = f.0.join("Rules.txt");
    let mut rules = tot_kit::parse_rules(&fs::read_to_string(&file).unwrap());
    let cosmic = rules.sections.get_mut("COSMIC").unwrap();
    cosmic.rows[18] = vec!["50".into()];
    cosmic.raw_lines[18] = "50 ; authored switching penalty".into();
    fs::write(&file, tot_kit::emit_rules(&rules)).unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    for _ in 0..20 {
        if c.view().unwrap().city_production[0].stored >= 10 {
            break;
        }
        end_round(&mut c);
    }
    let initial = c.view().unwrap().city_production[0].stored;
    assert!(initial >= 10);
    assert_eq!(c.view().unwrap().production_context_city, None);
    open_city(&mut c);
    let before = c.checkpoint().unwrap();
    fn select(c: &mut Client, item: i8) {
        button(c, "Choose production");
        let at = c
            .current_choices()
            .iter()
            .position(|(id, _)| *id == i32::from(item))
            .unwrap();
        arrows_to(c, at);
    }
    select(&mut c, -4);
    let retained = initial - initial / 2;
    assert!(c.frame().draws.iter().any(|d| matches!(d,Draw::Text{text,..} if text.contains(&format!("Of the {initial} shields in the box {} are lost.", initial - retained)))));
    assert_eq!(
        before,
        c.checkpoint().unwrap(),
        "draft selection only reads its quote"
    );
    key(&mut c, "Escape");
    assert_eq!(before, c.checkpoint().unwrap());
    select(&mut c, -4);
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Switch { .. })), "it asks");
    assert_eq!(before, c.checkpoint().unwrap());
    key(&mut c, "Enter");
    assert_eq!(c.view().unwrap().city_production[0].stored, retained);
    let active = c.checkpoint().unwrap();
    key(&mut c, "Ctrl+s");
    edit(&mut c, "budget-active");
    key(&mut c, "Enter");
    select(&mut c, 0);
    assert!(c.frame().draws.iter().any(
        |d| matches!(d,Draw::Text{text,..} if text.contains("lost by the last change come back"))
    ));
    key(&mut c, "Escape");
    assert_eq!(active, c.checkpoint().unwrap());
    key(&mut c, "Escape");
    assert_eq!(c.view().unwrap().production_context_city, None);
    open_city(&mut c);
    select(&mut c, 0);
    let new_retained = retained - retained / 2;
    assert!(c.frame().draws.iter().any(|d| matches!(d,Draw::Text{text,..} if text.contains(&format!("Of the {retained} shields in the box {} are lost.", retained - new_retained)))));
    key(&mut c, "Escape");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "budget-active");
    key(&mut c, "Enter");
    assert!(
        c.city_open,
        "active production context restores its city workspace"
    );
    assert_eq!(active, c.checkpoint().unwrap());
    select(&mut c, 0);
    key(&mut c, "Enter");
    assert_eq!(c.view().unwrap().city_production[0].stored, initial);
}

#[test]
fn quoted_city_purchase_and_sale_confirm_cancel_and_resume() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    open_city(&mut c);
    button(&mut c, "Choose production");
    let at = c
        .current_choices()
        .iter()
        .position(|(id, _)| *id == -4)
        .unwrap();
    arrows_to(&mut c, at);
    key(&mut c, "Enter");
    let original = c.checkpoint().unwrap();
    button(&mut c, "Buy production");
    assert!(matches!(c.modal, Some(Modal::Purchase { .. })));
    assert!(
        !c.buttons()
            .iter()
            .any(|b| matches!(b.action, Action::Accept)),
        "poor purchase has no confirm action"
    );
    key(&mut c, "Escape");
    assert_eq!(original, c.checkpoint().unwrap());
    let mut expected = None;
    for _ in 0..80 {
        let v = c.view().unwrap();
        assert!(
            v.observation.city_economy[0].buildings[0] & (1 << 4) == 0,
            "buy before natural completion"
        );
        if let Ok(q) = v.city_production[0].hurry {
            if q.price <= q.treasury {
                expected = Some(q);
                break;
            }
        }
        key(&mut c, "Escape");
        end_round(&mut c);
        open_city(&mut c);
    }
    let quote = expected.expect("recorded play must fund the quote");
    let before = c.checkpoint().unwrap();
    button(&mut c, "Buy production");
    key(&mut c, "Escape");
    assert_eq!(before, c.checkpoint().unwrap(), "cancel is inert");
    button(&mut c, "Buy production");
    let old = c.revision;
    key(&mut c, "Enter");
    let after = c.checkpoint().unwrap();
    assert_ne!(after, before);
    assert_eq!(c.view().unwrap().city_production[0].stored, quote.required);
    assert_eq!(
        c.view().unwrap().observation.treasury,
        quote.treasury - quote.price
    );
    assert!(c
        .input(
            old,
            99999,
            Input::Key {
                key: "Enter".into()
            }
        )
        .is_err());
    assert_eq!(after, c.checkpoint().unwrap());
    key(&mut c, "Ctrl+s");
    edit(&mut c, "bought");
    key(&mut c, "Enter");
    key(&mut c, "Escape");
    end_round(&mut c);
    open_city(&mut c);
    assert!(c.view().unwrap().observation.city_economy[0].buildings[0] & (1 << 4) != 0);
    fn open_sale(c: &mut Client) {
        button(c, "Improvements / sell");
        let at = c
            .current_choices()
            .iter()
            .position(|(id, _)| *id == 4)
            .unwrap();
        arrows_to(c, at);
        key(c, "Enter");
        assert!(matches!(c.modal, Some(Modal::Sale { .. })));
    }
    let before = c.checkpoint().unwrap();
    open_sale(&mut c);
    assert_eq!(before, c.checkpoint().unwrap(), "preview reads a clone");
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d,Draw::Text{text,..} if text.starts_with("Happy:"))));
    key(&mut c, "Escape");
    assert_eq!(before, c.checkpoint().unwrap());
    button(&mut c, "Improvements");
    let sell = c
        .buttons()
        .into_iter()
        .find(|b| matches!(b.action, Action::InspectSale(_, 4)))
        .expect("panel sale row");
    input(
        &mut c,
        Input::Click {
            x: sell.x + 3.,
            y: sell.y + 3.,
        },
    );
    assert!(matches!(c.modal, Some(Modal::Sale { .. })));
    key(&mut c, "Escape");
    assert_eq!(
        before,
        c.checkpoint().unwrap(),
        "panel sale inspection/cancel remains inert"
    );
    open_sale(&mut c);
    key(&mut c, "Enter");
    assert!(c.view().unwrap().observation.city_economy[0].buildings[0] & (1 << 4) == 0);
    key(&mut c, "Ctrl+l");
    edit(&mut c, "bought");
    key(&mut c, "Enter");
    assert_eq!(
        after,
        c.checkpoint().unwrap(),
        "reload retains purchased shields before creation"
    );
}

#[test]
fn original_bindings_activation_mouse_stacking_and_blink_are_inert_or_validated() {
    let f = Fixture::new();
    let mut c = f.client();
    unlisted(&mut c);
    start(&mut c);
    let before = c.checkpoint().unwrap();
    // S, F, R, I, M, O, E, a Settlers unit's P, Airlift (L) and a
    // non-Settlers unit's Paradrop (P) are implemented (#560, #561, #564)
    // and covered by their own route tests; only refusals are checked here.
    key(&mut c, "l");
    assert!(c.paradrop_pick.is_none());
    c.modal = None;
    if !c.active_is_settler() {
        key(&mut c, "p");
        assert!(c.paradrop_pick.is_none(), "an ordinary unit cannot drop");
        assert!(c.modal.is_none());
    }
    assert_eq!(c.checkpoint().unwrap(), before);
    let v = c.view().unwrap();
    let entity = c.active.unwrap();
    let u = v
        .observation
        .units
        .iter()
        .find(|u| u.index == entity.slot)
        .unwrap();
    let origin = (u.x, u.y);
    // Click the visible upper half of the unit, above its ground diamond.
    let (ax, ay) = c.anchor();
    input(&mut c, Input::Click { x: ax, y: ay - 40. });
    assert_eq!(c.inspect, Some(origin));
    let label = stack_key(&c, entity);
    button(&mut c, &label);
    assert!(
        c.moving,
        "the owner's Activate button route must enter Moving"
    );
    assert_eq!(c.active, Some(entity));
    assert_eq!(c.checkpoint().unwrap(), before);
    let frame = serde_json::to_string(&c.frame()).unwrap();
    assert!(frame.contains("\"kind\":\"unit_sprite\""));
    assert!(frame.contains("\"blink\":true"));
    assert_eq!(frame, serde_json::to_string(&c.frame()).unwrap());
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "rendering never advances game state"
    );
    key(&mut c, "v");
    assert!(!c.moving);
    let cursor = |c: &Client| {
        c.frame()
            .draws
            .iter()
            .find_map(|d| match d {
                Draw::Cursor { x, y, .. } => Some((*x, *y)),
                _ => None,
            })
            .unwrap()
    };
    let before_cursor = cursor(&c);
    key(&mut c, "6");
    assert_eq!(
        cursor(&c),
        (before_cursor.0 + 64. * c.zoom, before_cursor.1)
    );
    assert_eq!(c.inspect, Some((origin.0 + 2, origin.1)));
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "Viewing keypad only moves its cursor"
    );
    // A activates the inspected stack without requiring a mode toggle.
    c.inspect = Some(origin);
    key(&mut c, "a");
    if matches!(c.modal, Some(Modal::Units { .. })) {
        key(&mut c, "ArrowDown");
        key(&mut c, "Enter");
    }
    assert!(c.moving);
    assert!(c.modal.is_none());
    key(&mut c, "c");
    let (ax, ay) = c.anchor();
    let v = c.view().unwrap();
    let selected = c.active.unwrap();
    let u = v
        .observation
        .units
        .iter()
        .find(|u| u.index == selected.slot)
        .unwrap();
    let (dx, dy) = [
        (2, 0),
        (-2, 0),
        (0, -2),
        (0, 2),
        (1, -1),
        (-1, -1),
        (1, 1),
        (-1, 1),
    ]
    .into_iter()
    .find(|(dx, dy)| {
        let (x, y) = (i32::from(u.x) + dx, i32::from(u.y) + dy);
        x >= 0
            && y >= 0
            && x < i32::from(v.observation.w2)
            && y < i32::from(v.observation.h)
            && v.observation.seen[y as usize * (v.observation.w2 as usize / 2) + x as usize / 2]
                .is_some_and(|t| t.terrain != 10)
    })
    .unwrap();
    input(
        &mut c,
        Input::Click {
            x: ax + f64::from(dx) * 32.,
            y: ay + f64::from(dy) * 16.,
        },
    );
    assert_eq!(c.status, "moved");
    let u = c
        .view()
        .unwrap()
        .observation
        .units
        .into_iter()
        .find(|u| u.index == selected.slot)
        .unwrap();
    assert_eq!(
        (u.x, u.y),
        (
            (i32::from(origin.0) + dx) as u16,
            (i32::from(origin.1) + dy) as u16
        )
    );
    assert_ne!(c.checkpoint().unwrap(), before);
}

#[test]
#[ignore = "install-backed mouse movement fixture from the generated warrior encounter"]
fn generated_warrior_mouse_fixture() {
    let home = std::env::var("CIVTOT_HOME").unwrap();
    let before = fs::read_to_string(std::env::var("TOTENGINE_MOVEMENT_SOURCE").unwrap()).unwrap();
    let out = PathBuf::from(std::env::var("TOTENGINE_MOVEMENT_OUT").unwrap());
    fs::create_dir_all(&out).unwrap();
    let mut c = seeded_client(home, out.clone());
    storage::save(&out, "source", &before).unwrap();
    button(&mut c, "Load");
    edit(&mut c, "source");
    key(&mut c, "Enter");
    // Warrior #1 is reached through ordinary selection, never a world mutation.
    for _ in 0..100 {
        if c.active.is_some_and(|e| e.slot == 1) {
            break;
        }
        key(&mut c, "w");
    }
    let v = c.view().unwrap();
    let actor = c.active.unwrap();
    assert_eq!(actor.slot, 1);
    let u = v
        .observation
        .units
        .iter()
        .find(|u| u.index == actor.slot)
        .unwrap();
    let (x, y) = (u.x, u.y);
    assert!(u.moves_left > 0);
    let (dx, dy) = [
        (2, 0),
        (-2, 0),
        (0, -2),
        (0, 2),
        (1, -1),
        (-1, -1),
        (1, 1),
        (-1, 1),
    ]
    .into_iter()
    .find(|(dx, dy)| {
        let (tx, ty) = (i32::from(x) + dx, i32::from(y) + dy);
        tx >= 0
            && ty >= 0
            && tx < i32::from(v.observation.w2)
            && ty < i32::from(v.observation.h)
            && v.observation.seen[ty as usize * (v.observation.w2 as usize / 2) + tx as usize / 2]
                .is_some_and(|t| t.terrain != 10)
            && !v
                .observation
                .units
                .iter()
                .any(|u| i32::from(u.x) == tx && i32::from(u.y) == ty)
            && !v
                .observation
                .cities
                .iter()
                .any(|u| i32::from(u.x) == tx && i32::from(u.y) == ty)
    })
    .unwrap();
    fs::write(out.join("before.cth"), c.checkpoint().unwrap()).unwrap();
    c.moving = false;
    c.center();
    input(&mut c, Input::Click { x: 380., y: 390. });
    let label = stack_key(&c, actor);
    button(&mut c, &label);
    assert!(c.moving);
    input(
        &mut c,
        Input::Click {
            x: 380. + f64::from(dx) * 32.,
            y: 390. + f64::from(dy) * 16.,
        },
    );
    assert_eq!(c.status, "moved");
    fs::write(out.join("after.cth"), c.checkpoint().unwrap()).unwrap();
    fs::write(
        out.join("route.json"),
        serde_json::to_string_pretty(
            &serde_json::json!({"actor":actor.slot,"x":x,"y":y,"dx":dx,"dy":dy}),
        )
        .unwrap(),
    )
    .unwrap();
}

pub(super) fn end_round(c: &mut Client) {
    research(c);
    key(c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(c, "Enter");
    }
    ready(c);
    research(c);
}
pub(super) fn build_pair(c: &mut Client) {
    for _ in 0..3 {
        button(c, "Civilizations");
    }
    for _ in 0..4 {
        button(c, "Difficulty");
    }
    start(c);
    founding(c);
    button(c, "Choose production");
    let item = c
        .current_choices()
        .iter()
        .find(|(id, _)| {
            *id >= 0
                && c.loaded
                    .as_ref()
                    .unwrap()
                    .resources
                    .rules
                    .unit_role(*id as usize)
                    != Some(5)
        })
        .unwrap()
        .0;
    let index = c
        .current_choices()
        .iter()
        .position(|(id, _)| *id == item)
        .unwrap();
    for _ in 0..index / 12 {
        button(c, "Next page");
    }
    click_point(c, (220., 177. + (index % 12) as f64 * 29.));
    key(c, "Enter");
    for _ in 0..100 {
        if c.view().unwrap().units.len() >= 2 {
            return;
        }
        end_round(c);
    }
    panic!("no pair built: {}", c.status);
}
fn unit_at(c: &Client, e: Entity) -> engine::player::UnitView {
    c.view()
        .unwrap()
        .observation
        .units
        .into_iter()
        .find(|u| u.index == e.slot)
        .unwrap()
}
fn point(c: &Client, e: Entity, sy: f64) -> (f64, f64) {
    let u = unit_at(c, e);
    (
        c.pan.0 + f64::from(u.x) * 32. * c.zoom,
        c.pan.1 + f64::from(u.y) * 16. * c.zoom + sy * c.zoom,
    )
}
fn click_point(c: &mut Client, p: (f64, f64)) {
    input(c, Input::Click { x: p.0, y: p.1 });
}
pub(super) fn land_step(c: &Client, e: Entity) -> (i32, i32) {
    let v = c.view().unwrap();
    let u = unit_at(c, e);
    [
        (2, 0),
        (-2, 0),
        (0, -2),
        (0, 2),
        (1, -1),
        (-1, -1),
        (1, 1),
        (-1, 1),
    ]
    .into_iter()
    .find(|(dx, dy)| {
        let (x, y) = (i32::from(u.x) + dx, i32::from(u.y) + dy);
        x >= 0
            && y >= 0
            && x < i32::from(v.observation.w2)
            && y < i32::from(v.observation.h)
            && v.observation.seen[y as usize * (v.observation.w2 as usize / 2) + x as usize / 2]
                .is_some_and(|t| t.terrain != 10)
            && !v
                .observation
                .units
                .iter()
                .any(|u| i32::from(u.x) == x && i32::from(u.y) == y)
            && !v
                .observation
                .cities
                .iter()
                .any(|u| i32::from(u.x) == x && i32::from(u.y) == y)
    })
    .unwrap()
}

#[test]
fn mouse_switches_different_units_and_stack_selection_never_spends_moves() {
    let f = Fixture::new();
    let mut c = f.client();
    build_pair(&mut c);
    let units = c.view().unwrap().units;
    let a = units[0];
    let b = units[1];
    let before = c.checkpoint().unwrap();
    // Both stand in the city, which a click opens; the right button has its units.
    let (x, y) = point(&c, a, -20.);
    input(&mut c, Input::RightClick { x, y });
    let choose = |b: &Button, e: Entity| matches!(b.action, Action::Unit(u) if u == e);
    let row = c.buttons().into_iter().find(|r| choose(r, b)).unwrap();
    click_point(&mut c, (row.x + 9., row.y + 9.));
    assert_eq!(c.active, Some(b));
    assert!(c.moving);
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "stack selection is presentation only"
    );
    let (dx, dy) = land_step(&c, b);
    c.step(dx, dy).unwrap();
    end_round(&mut c);
    c.action(Action::Unit(a)).unwrap();
    let baseline = c.checkpoint().unwrap();
    for viewing in [false, true] {
        for zoom in [1., 1.25, 0.8] {
            c.zoom = zoom;
            c.action(Action::Unit(a)).unwrap();
            if viewing {
                key(&mut c, "v");
            }
            let p = point(&c, b, -20.);
            click_point(&mut c, p);
            assert_eq!(c.active, Some(b), "click another unit in either mode");
            assert!(c.moving);
            assert_eq!(
                c.checkpoint().unwrap(),
                baseline,
                "click did not move the previous actor"
            );
            assert!(c.frame().draws.iter().any(
                |d| matches!(d,Draw::UnitSprite{unit,selected:true,blink:true,..} if *unit==b.slot)
            ));
            assert!(
                !c.frame()
                    .draws
                    .iter()
                    .any(|d| matches!(d, Draw::Cursor { .. })),
                "Moving blinks the sprite, not a tile"
            );
        }
    }
    // Snapshot identities, not just slots, survive across a stack chooser.
    c.action(Action::Unit(a)).unwrap();
    let (x, y) = point(&c, a, -20.);
    input(&mut c, Input::RightClick { x, y });
    let row = c.buttons().into_iter().find(|r| choose(r, a)).unwrap();
    click_point(&mut c, (row.x + 9., row.y + 9.));
    assert_eq!(c.active, Some(a));
    assert_eq!(c.checkpoint().unwrap(), baseline);
}

#[test]
fn exhaustion_selects_next_then_end_turn_without_retargeting_queued_input() {
    let f = Fixture::new();
    let mut c = f.client();
    build_pair(&mut c);
    let units = c.view().unwrap().units;
    let a = units[0];
    let b = units[1];
    c.action(Action::Unit(a)).unwrap();
    let turn = c.view().unwrap().observation.turn;
    let revision = c.revision;
    key(&mut c, " ");
    assert_eq!(c.active, Some(b));
    assert!(c.moving);
    assert_eq!(unit_at(&c, a).moves_left, 0);
    let checkpoint = c.checkpoint().unwrap();
    assert!(c
        .input(revision, 99999, Input::Key { key: "6".into() })
        .is_err());
    assert_eq!(
        c.checkpoint().unwrap(),
        checkpoint,
        "queued move must not act on new selection"
    );
    c.action(Action::Unit(a)).unwrap();
    assert!(!c.moving);
    assert!(c.status.contains("no moves"));
    assert!(!c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::UnitSprite { blink: true, .. })));
    key(&mut c, "v");
    assert_eq!(c.active, Some(b));
    assert!(c.moving);
    key(&mut c, " ");
    assert!(!c.moving);
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d,Draw::Text{text,..} if text=="End of Turn")));
    input(&mut c, Input::Tick);
    assert_eq!(c.view().unwrap().observation.turn, turn);
    assert!(matches!(c.buttons()[c.focus_button].action, Action::End));
    key(&mut c, "Tab");
    assert!(!matches!(c.buttons()[c.focus_button].action, Action::End));
    key(&mut c, "ShiftTab");
    assert!(matches!(c.buttons()[c.focus_button].action, Action::End));
    // Returning from city inspection restores the visible end-turn default.
    open_city(&mut c);
    key(&mut c, "Escape");
    assert!(matches!(c.buttons()[c.focus_button].action, Action::End));
    let old_revision = c.revision;
    key(&mut c, "Enter");
    let ended = c.checkpoint().unwrap();
    assert!(c
        .input(
            old_revision,
            99998,
            Input::Key {
                key: "Enter".into()
            }
        )
        .is_err());
    assert_eq!(ended, c.checkpoint().unwrap());
    ready(&mut c);
    research(&mut c);
    assert_eq!(c.view().unwrap().observation.turn, turn + 1);
    assert!(c.moving);
    assert!(unit_at(&c, c.active.unwrap()).moves_left > 0);
}

#[test]
#[ignore = "install-backed normal-play two-unit selection fixture"]
fn generated_selection_fixture() {
    let home = std::env::var("CIVTOT_HOME").unwrap();
    let out = PathBuf::from(std::env::var("TOTENGINE_SELECTION_OUT").unwrap());
    fs::create_dir_all(&out).unwrap();
    let mut c = seeded_client(home, out.clone());
    build_pair(&mut c);
    let units = c.view().unwrap().units;
    assert_eq!(units.len(), 2);
    let a = units[0];
    let b = units[1];
    fs::write(out.join("stack.cth"), c.checkpoint().unwrap()).unwrap();
    let p = point(&c, a, 0.);
    click_point(&mut c, p);
    assert!(matches!(c.modal, Some(Modal::Units { .. })));
    c.choice = Some(b.slot as i32);
    key(&mut c, "Enter");
    let (dx, dy) = land_step(&c, b);
    c.step(dx, dy).unwrap();
    end_round(&mut c);
    assert_eq!(
        c.view().unwrap().units.len(),
        2,
        "fixture needs exactly two own units"
    );
    assert!(unit_at(&c, a).moves_left > 0 && unit_at(&c, b).moves_left > 0);
    c.action(Action::Unit(a)).unwrap();
    let before = c.checkpoint().unwrap();
    fs::write(out.join("before.cth"), &before).unwrap();
    let source = unit_at(&c, a);
    let target = unit_at(&c, b);
    let sprite = c
        .atlas()
        .unwrap()
        .sprites
        .get(&format!("unit-{}", target.type_id))
        .unwrap();
    let opaque: Vec<_> = (0..sprite.h)
        .filter_map(|row| {
            let cols: Vec<_> = (0..sprite.w)
                .filter(|&col| sprite.rgba[((row * sprite.w + col) * 4 + 3) as usize] == 255)
                .collect();
            cols.get(cols.len() / 2).copied().map(|col| (col, row))
        })
        .collect();
    let hit_points:Vec<_>=[0,opaque.len()/2,opaque.len()-1].into_iter().map(|k|{
        let(col,row)=opaque[k];let at=((row*sprite.w+col)*4) as usize;
        serde_json::json!({"x":(f64::from(col)+0.5)/f64::from(sprite.w),"y":(f64::from(row)+0.5)/f64::from(sprite.h),"rgb":format!("#{:02x}{:02x}{:02x}",sprite.rgba[at],sprite.rgba[at+1],sprite.rgba[at+2])})
    }).collect();
    let delta = land_step(&c, b);
    // Directly click a DIFFERENT own unit while already Moving. No W or
    // Activate button preselects it; selection must leave the checkpoint intact.
    let (px, py) = point(&c, b, 0.);
    let hx = hit_points[1]["x"].as_f64().unwrap();
    let hy = hit_points[1]["y"].as_f64().unwrap();
    click_point(&mut c, (px - 32. + hx * 64., py - 48. + hy * 64.));
    assert_eq!(c.active, Some(b));
    assert!(c.moving);
    assert_eq!(c.checkpoint().unwrap(), before);
    c.step(delta.0, delta.1).unwrap();
    assert_eq!(c.status, "moved");
    assert_eq!(unit_at(&c, b).moves_left, 0, "choose a one-turn empty move");
    assert_eq!(c.active, Some(a));
    assert!(c.moving);
    fs::write(out.join("after-move.cth"), c.checkpoint().unwrap()).unwrap();
    key(&mut c, " ");
    assert!(!c.moving);
    fs::write(out.join("after-skip.cth"), c.checkpoint().unwrap()).unwrap();
    end_round(&mut c);
    assert!(c.moving);
    fs::write(out.join("after-turn.cth"), c.checkpoint().unwrap()).unwrap();
    fs::write(
        out.join("route.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "source":{"slot":a.slot,"id":a.id,"x":source.x,"y":source.y,"moves":source.moves_left},
            "target":{"slot":b.slot,"id":b.id,"x":target.x,"y":target.y,"moves":target.moves_left},
            "hit_points":hit_points,"move_delta":delta,"turn":c.view().unwrap().observation.turn-1
        }))
        .unwrap(),
    )
    .unwrap();
    println!("Two-unit selection fixture: {}", out.display());
}

#[test]
#[ignore = "install-backed recorded city production input route"]
fn generated_city_production_fixture() {
    let home = std::env::var("CIVTOT_HOME").expect("set CIVTOT_HOME");
    let out = PathBuf::from(std::env::var("TOTENGINE_PRODUCTION_OUT").expect("set private output"));
    fs::create_dir_all(&out).unwrap();
    let mut c = seeded_client(home, out.clone());
    for _ in 0..3 {
        button(&mut c, "Civilizations");
    }
    for _ in 0..2 {
        button(&mut c, "Difficulty");
    }
    start(&mut c);
    founding(&mut c);
    fn choose(c: &mut Client, item: i8) {
        button(c, "Choose production");
        let at = c
            .current_choices()
            .iter()
            .position(|(id, _)| *id == i32::from(item))
            .expect("legal target");
        arrows_to(c, at);
        key(c, "Enter");
    }
    button(&mut c, "Choose production");
    let target = c
        .current_choices()
        .iter()
        .find_map(|(id, _)| (-35..=-2).contains(id).then_some(*id as i8))
        .expect("initial saleable improvement");
    key(&mut c, "Escape");
    choose(&mut c, target);
    let building = (-target) as usize;
    let mut routes = Vec::new();
    // Each scenario starts from a genuine recorded checkpoint. Route inputs
    // are also executed here; actual adapters must reproduce every byte.
    fn scenario(
        c: &mut Client,
        out: &Path,
        routes: &mut Vec<serde_json::Value>,
        name: &str,
        actions: &[(&str, &str)],
    ) {
        fs::write(
            out.join(format!("{name}-before.cth")),
            c.checkpoint().unwrap(),
        )
        .unwrap();
        let mut inputs = Vec::new();
        for (kind, value) in actions {
            if *kind == "button" && *value == "Manage city" && !c.city_open {
                for i in city_open_inputs(c) {
                    input(c, i.clone());
                    inputs.push(i);
                }
                continue;
            }
            if *kind == "button" {
                let b = c
                    .buttons()
                    .into_iter()
                    .find(|b| b.label == *value)
                    .unwrap_or_else(|| panic!("missing {value}"));
                let i = Input::Click {
                    x: b.x + 12.,
                    y: b.y + 8.,
                };
                input(c, i.clone());
                inputs.push(i);
            } else {
                let i = Input::Key {
                    key: (*value).into(),
                };
                input(c, i.clone());
                inputs.push(i);
            }
        }
        fs::write(
            out.join(format!("{name}-after.cth")),
            c.checkpoint().unwrap(),
        )
        .unwrap();
        routes.push(serde_json::json!({"name":name,"inputs":inputs}));
    }
    // Keep starting state outside city: load restores only recorded context.
    assert!(!c.city_open);
    assert!(
        c.view().unwrap().city_production[0]
            .hurry
            .as_ref()
            .unwrap()
            .price
            > c.view().unwrap().observation.treasury
    );
    scenario(
        &mut c,
        &out,
        &mut routes,
        "poor",
        &[
            ("button", "Manage city"),
            ("button", "Buy production"),
            ("key", "Enter"),
            ("key", "Escape"),
        ],
    );
    // Poor Enter cancels; Escape leaves the city.
    assert!(!c.city_open);
    for _ in 0..150 {
        let v = c.view().unwrap();
        if let Ok(q) = &v.city_production[0].hurry {
            if q.price > 0 && q.price <= q.treasury {
                break;
            }
        }
        assert_eq!(
            v.observation.city_economy[0].buildings[building / 8] & (1 << (building % 8)),
            0,
            "buy before completion"
        );
        end_round(&mut c);
    }
    let q = c.view().unwrap().city_production[0].hurry.unwrap();
    assert!(
        q.price > 0 && q.price <= q.treasury,
        "normal play funds purchase"
    );
    scenario(
        &mut c,
        &out,
        &mut routes,
        "buycancel",
        &[
            ("button", "Manage city"),
            ("button", "Buy production"),
            ("key", "Escape"),
            ("key", "Escape"),
        ],
    );
    scenario(
        &mut c,
        &out,
        &mut routes,
        "buy",
        &[
            ("button", "Manage city"),
            ("button", "Buy production"),
            ("key", "Enter"),
        ],
    );
    assert_eq!(c.view().unwrap().city_production[0].stored, q.required);
    // Save/load of buy-after restores its active city context. Return to map
    // before advancing to completion, then isolate the sale route.
    key(&mut c, "Escape");
    end_round(&mut c);
    assert_ne!(
        c.view().unwrap().observation.city_economy[0].buildings[building / 8]
            & (1 << (building % 8)),
        0
    );
    open_city(&mut c);
    button(&mut c, "Improvements / sell");
    let at = c
        .current_choices()
        .iter()
        .position(|(id, _)| *id == i32::from(-target))
        .unwrap();
    key(&mut c, "Escape");
    key(&mut c, "Escape");
    // Cancel and acceptance share the same actual picker path.
    let mut sale = vec![("button", "Manage city"), ("button", "Improvements / sell")];
    for _ in 0..=at {
        sale.push(("key", "ArrowDown"));
    }
    sale.push(("key", "Enter"));
    sale.push(("key", "Escape"));
    sale.push(("key", "Escape"));
    scenario(&mut c, &out, &mut routes, "salecancel", &sale);
    let confirm = sale.len() - 2;
    sale[confirm] = ("key", "Enter");
    sale.pop();
    scenario(&mut c, &out, &mut routes, "sale", &sale);
    assert_eq!(
        c.view().unwrap().observation.city_economy[0].buildings[building / 8]
            & (1 << (building % 8)),
        0
    );
    key(&mut c, "Escape");
    choose(&mut c, 0);
    for _ in 0..20 {
        if c.view().unwrap().city_production[0].stored >= 3 {
            break;
        }
        end_round(&mut c);
    }
    let initial = c.view().unwrap().city_production[0].stored;
    assert!(initial >= 3);
    fn picker(c: &mut Client, item: i8) -> Vec<(&'static str, &'static str)> {
        button(c, "Choose production");
        let at = c
            .current_choices()
            .iter()
            .position(|(id, _)| *id == i32::from(item))
            .unwrap();
        // The list begins at what is built now.
        let rows = c.current_choices();
        let now = rows.iter().position(|r| Some(r.0) == c.choice).unwrap();
        let arrow = if at < now { "ArrowUp" } else { "ArrowDown" };
        key(c, "Escape");
        let mut a = vec![("button", "Choose production")];
        for _ in 0..at.abs_diff(now) {
            a.push(("key", arrow));
        }
        a.push(("key", "Enter"));
        a
    }
    let mut switch = picker(&mut c, target);
    switch.insert(0, ("button", "Manage city"));
    let mut cancel = switch.clone();
    *cancel.last_mut().unwrap() = ("key", "Escape");
    cancel.push(("key", "Escape"));
    scenario(&mut c, &out, &mut routes, "switchcancel", &cancel);
    // Shields would be lost: the client asks, and the change has the focus.
    switch.push(("key", "Enter"));
    scenario(&mut c, &out, &mut routes, "switch", &switch);
    assert!(c.view().unwrap().city_production[0].stored < initial);
    let restore = picker(&mut c, 0);
    scenario(&mut c, &out, &mut routes, "restore", &restore);
    assert_eq!(c.view().unwrap().city_production[0].stored, initial);
    scenario(&mut c, &out, &mut routes, "close", &[("key", "Escape")]);
    fs::write(
        out.join("route.json"),
        serde_json::to_string_pretty(&routes).unwrap() + "\n",
    )
    .unwrap();
}

#[test]
fn city_panels_inspect_without_orders_and_retain_panel_through_navigation_and_reload() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    button(&mut c, "Choose production");
    let at = c
        .current_choices()
        .iter()
        .position(|(id, _)| {
            *id >= 0
                && c.loaded
                    .as_ref()
                    .unwrap()
                    .resources
                    .rules
                    .unit_role(*id as usize)
                    != Some(5)
        })
        .unwrap();
    arrows_to(&mut c, at);
    key(&mut c, "Enter");
    for _ in 0..40 {
        if !c.view().unwrap().city_info[0].supported.is_empty() {
            break;
        }
        end_round(&mut c);
    }
    assert!(!c.view().unwrap().city_info[0].supported.is_empty());
    open_city(&mut c);
    let before = c.checkpoint().unwrap();
    for (label, panel) in [
        ("Info", CityPanel::Info),
        ("Support", CityPanel::Support),
        ("Improvements", CityPanel::Improvements),
        ("Happy", CityPanel::Happy),
    ] {
        button(&mut c, label);
        assert_eq!(c.city_panel, panel);
        assert_eq!(
            c.buttons().iter().any(|b| b.label.contains("[Space]")),
            panel == CityPanel::Info,
            "only Info advertises the tile keyboard shortcut"
        );
        assert!(c
            .buttons()
            .iter()
            .any(|b| matches!(b.action, Action::Worker(_, _))));
        assert_eq!(
            before,
            c.checkpoint().unwrap(),
            "panel inspection cannot issue an order"
        );
        if panel != CityPanel::Info {
            let tile = c.city_tile;
            key(&mut c, "ArrowRight");
            key(&mut c, " ");
            assert_eq!(
                c.city_tile, tile,
                "hidden tile keys have no action outside Info"
            );
            assert_eq!(before, c.checkpoint().unwrap());
        }
    }
    button(&mut c, "Support");
    let v = c.view().unwrap();
    let u = &v.city_info[0].supported[0];
    let name =
        c.loaded.as_ref().unwrap().resources.rules.unit_names()[u.type_id as usize].to_string();
    assert!(
        c.frame()
            .draws
            .iter()
            .any(|d| matches!(d,Draw::Text{text,..} if text==&name))
            && !texts_of(&c).iter().any(|t| t.contains('#')),
        "the unit stands there by its name, and by no number of the program (unit {})",
        u.slot
    );
    button(&mut c, "Choose production");
    let at = c
        .current_choices()
        .iter()
        .position(|(id, _)| *id == -4)
        .unwrap();
    arrows_to(&mut c, at);
    key(&mut c, "Enter");
    let active = c.checkpoint().unwrap();
    assert!(c.view().unwrap().production_context_city.is_some());
    button(&mut c, "Support");
    button(&mut c, "Happy");
    assert_eq!(
        active,
        c.checkpoint().unwrap(),
        "tabs preserve the recorded city budget"
    );
    let economy = c.view().unwrap().observation.city_economy;
    key(&mut c, "PageDown");
    assert_eq!(c.city_panel, CityPanel::Happy);
    assert_eq!(c.view().unwrap().production_context_city, None);
    assert_eq!(
        economy,
        c.view().unwrap().observation.city_economy,
        "navigation closes interaction context, not economics"
    );
    let closed = c.checkpoint().unwrap();
    key(&mut c, "Ctrl+s");
    edit(&mut c, "panels");
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "panels");
    key(&mut c, "Enter");
    assert!(c.city_open);
    assert_eq!(c.city_panel, CityPanel::Happy);
    assert_eq!(c.view().unwrap().production_context_city, None);
    assert_eq!(
        closed,
        c.checkpoint().unwrap(),
        "load retains gameplay independently of presentation panel"
    );
}

#[test]
#[ignore = "install-backed recorded city panel input route"]
fn generated_city_panels_fixture() {
    let base =
        PathBuf::from(std::env::var("TOTENGINE_PANEL_INPUTS").expect("private v0.15 fixture root"));
    let out = PathBuf::from(std::env::var("TOTENGINE_PANELS_OUT").expect("private output"));
    fs::create_dir_all(&out).unwrap();
    let mut c = seeded_client(std::env::var("CIVTOT_HOME").unwrap(), out.clone());
    let mut routes = Vec::new();
    fn load_city(c: &mut Client, source: &Path) {
        let name = format!("source{}", storage::nonce().unwrap());
        fs::copy(source, c.saves.join(format!("{name}.cth"))).unwrap();
        if c.loaded.is_none() {
            button(c, "Load");
        } else {
            key(c, "Ctrl+l");
        }
        edit(c, &name);
        key(c, "Enter");
        if !c.city_open {
            open_city(c);
        }
        button(c, "Info");
    }
    fn mark(c: &Client, out: &Path, name: &str, end: &str) {
        fs::write(
            out.join(format!("{name}-{end}.cth")),
            c.checkpoint().unwrap(),
        )
        .unwrap();
    }
    fn step(c: &Client, inputs: &mut Vec<serde_json::Value>, input: Input) {
        inputs.push(serde_json::json!({"input":input,"panel":c.city_panel.label(),
            "page":c.city_panel_page.min(c.city_panel_pages()-1)+1,"pages":c.city_panel_pages(),
            "modal":if matches!(c.modal,Some(Modal::Sale{..})){Some("Confirm improvement sale")}else{None},
            "text":c.view().and_then(|v|c.city.and_then(|city|v.city_info.into_iter().find(|d|d.index==city.slot))).and_then(|d|match c.city_panel {
                CityPanel::Info=>Some(format!("Own units present: {}",d.present.len())),
                CityPanel::Support=>Some(format!("Supported units: {}",d.supported.len())),_=>None})}));
    }
    fn click(c: &mut Client, inputs: &mut Vec<serde_json::Value>, label: &str) {
        let b = c
            .buttons()
            .into_iter()
            .find(|b| b.label == label)
            .unwrap_or_else(|| panic!("missing {label}"));
        let i = Input::Click {
            x: b.x + 12.,
            y: b.y + 8.,
        };
        input(c, i.clone());
        step(c, inputs, i);
    }
    fn press(c: &mut Client, inputs: &mut Vec<serde_json::Value>, key: &str) {
        let i = Input::Key { key: key.into() };
        input(c, i.clone());
        step(c, inputs, i);
    }
    fn finish(
        c: &Client,
        out: &Path,
        routes: &mut Vec<serde_json::Value>,
        name: &str,
        inputs: Vec<serde_json::Value>,
    ) {
        mark(c, out, name, "after");
        routes.push(serde_json::json!({"name":name,"inputs":inputs,"open_city":true,"panel":c.city_panel.label(),"heading":c.frame().draws.iter().find_map(|d|match d {Draw::Text{y,text,size,..} if *y>=88. && *y<170. && *size==style::TYPE_TITLE=>Some(text.clone()),_=>None}).unwrap()}));
    }
    let mature = base.join("citizens/mature.cth");
    load_city(&mut c, &mature);
    mark(&c, &out, "overview", "before");
    let unchanged = c.checkpoint().unwrap();
    let mut actions = Vec::new();
    click(&mut c, &mut actions, "Support");
    if c.city_panel_pages() > 1 {
        click(&mut c, &mut actions, "Next page");
        click(&mut c, &mut actions, "Previous page");
    }
    click(&mut c, &mut actions, "Improvements");
    click(&mut c, &mut actions, "Happy");
    assert_eq!(unchanged, c.checkpoint().unwrap());
    finish(&c, &out, &mut routes, "overview", actions);

    load_city(&mut c, &mature);
    mark(&c, &out, "entertainer", "before");
    let tile = c.view().unwrap().city_citizens[0]
        .radius
        .iter()
        .take(20)
        .position(|t| t.worked)
        .unwrap();
    let mut actions = Vec::new();
    click(&mut c, &mut actions, "Happy");
    let (x, y) = super::city::spot(tile);
    let i = Input::Click { x, y };
    input(&mut c, i.clone());
    step(&c, &mut actions, i);
    assert_eq!(c.city_panel, CityPanel::Happy);
    assert_eq!(c.view().unwrap().city_citizens[0].specialists, vec![1]);
    let stages = c.view().unwrap().city_info[0].happiness;
    assert_ne!(
        stages[0], stages[1],
        "fixture must demonstrate a real luxury stage"
    );
    finish(&c, &out, &mut routes, "entertainer", actions);
    mark(&c, &out, "specialists", "before");
    let mut actions = Vec::new();
    click(&mut c, &mut actions, "Happy");
    for label in ["1: Entertainer", "1: Tax collector", "1: Scientist"] {
        click(&mut c, &mut actions, label);
    }
    finish(&c, &out, &mut routes, "specialists", actions);

    for (name, accept) in [("salecancel", false), ("sale", true)] {
        load_city(&mut c, &base.join("production/sale-before.cth"));
        mark(&c, &out, name, "before");
        let before = c.checkpoint().unwrap();
        let mut actions = Vec::new();
        click(&mut c, &mut actions, "Improvements");
        let b = c
            .buttons()
            .into_iter()
            .find(|b| matches!(b.action, Action::InspectSale(_, _)))
            .unwrap();
        let i = Input::Click {
            x: b.x + 3.,
            y: b.y + 3.,
        };
        input(&mut c, i.clone());
        step(&c, &mut actions, i);
        assert!(matches!(c.modal, Some(Modal::Sale { .. })));
        press(
            &mut c,
            &mut actions,
            if accept { "Enter" } else { "Escape" },
        );
        assert_eq!(c.city_panel, CityPanel::Improvements);
        if !accept {
            assert_eq!(before, c.checkpoint().unwrap());
        }
        finish(&c, &out, &mut routes, name, actions);
    }
    load_city(&mut c, &base.join("encounter/after-capture.cth"));
    // This generated fixture already has two own cities; the defeated size-one
    // foreign city was razed. Move the surviving home-city warrior into the
    // other own city through ordinary recorded keypad orders, with explicit
    // reselection after exhaustion. Do not inject a visiting-unit state.
    key(&mut c, "Escape");
    for direction in ["4", "7"] {
        if c.view()
            .unwrap()
            .observation
            .units
            .iter()
            .find(|u| u.index == 0)
            .unwrap()
            .moves_left
            == 0
        {
            end_round(&mut c);
        }
        for _ in 0..100 {
            if c.active.is_some_and(|u| u.slot == 0) {
                break;
            }
            key(&mut c, "w");
        }
        assert!(c.active.is_some_and(|u| u.slot == 0));
        if !c.moving {
            key(&mut c, "v");
        }
        key(&mut c, direction);
        assert!(
            c.modal.is_none(),
            "normal own-city route must not need a combat choice"
        );
    }
    open_city(&mut c);
    button(&mut c, "Info");
    assert!(c.view().unwrap().cities.len() >= 2);
    mark(&c, &out, "navigation", "before");
    let unchanged = c.checkpoint().unwrap();
    let original = c.city;
    let mut actions = Vec::new();
    click(&mut c, &mut actions, "Support");
    press(&mut c, &mut actions, "PageDown");
    assert_ne!(original, c.city);
    assert_eq!(c.city_panel, CityPanel::Support);
    let v = c.view().unwrap();
    let home = v
        .city_info
        .iter()
        .find(|d| d.index == original.unwrap().slot)
        .unwrap();
    assert!(
        home.supported
            .iter()
            .any(|u| !home.present.iter().any(|p| p.id == u.id)),
        "navigation fixture must include a supported-away unit"
    );
    let visited = v
        .city_info
        .iter()
        .find(|d| d.index == c.city.unwrap().slot)
        .unwrap();
    assert!(
        visited.present.iter().any(|u| u.shields.is_none()),
        "visited city must contain a unit supported elsewhere or without a home"
    );
    click(&mut c, &mut actions, "Info");
    click(&mut c, &mut actions, "Support");
    press(&mut c, &mut actions, "PageUp");
    assert_eq!(original, c.city);
    assert_eq!(unchanged, c.checkpoint().unwrap());
    finish(&c, &out, &mut routes, "navigation", actions);

    for (name, navigate) in [("budgettabs", false), ("budgetnav", true)] {
        load_city(&mut c, &base.join("production/switch-after.cth"));
        assert!(c.view().unwrap().production_context_city.is_some());
        mark(&c, &out, name, "before");
        let before = c.checkpoint().unwrap();
        let economy = c.view().unwrap().observation.city_economy;
        let mut actions = Vec::new();
        for label in ["Support", "Improvements", "Happy"] {
            click(&mut c, &mut actions, label);
        }
        if navigate {
            press(&mut c, &mut actions, "PageDown");
            assert_eq!(c.view().unwrap().production_context_city, None);
        } else {
            assert_eq!(before, c.checkpoint().unwrap());
        }
        assert_eq!(economy, c.view().unwrap().observation.city_economy);
        finish(&c, &out, &mut routes, name, actions);
    }
    fs::write(
        out.join("route.json"),
        serde_json::to_string_pretty(&routes).unwrap() + "\n",
    )
    .unwrap();
}

#[test]
fn checkpoint_load_defaults_to_info_only_after_leaving_city_workspace() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    open_city(&mut c);
    button(&mut c, "Choose production");
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(c.view().unwrap().production_context_city.is_some());
    let saved = c.checkpoint().unwrap();
    key(&mut c, "Ctrl+s");
    edit(&mut c, "budget");
    key(&mut c, "Enter");
    button(&mut c, "Happy");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "budget");
    key(&mut c, "Enter");
    assert!(c.city_open);
    assert_eq!(c.city_panel, CityPanel::Happy);
    assert_eq!(c.checkpoint().unwrap(), saved);

    key(&mut c, "Escape");
    assert!(!c.city_open);
    let before_failed_load = c.checkpoint().unwrap();
    key(&mut c, "Ctrl+l");
    edit(&mut c, "missing");
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Load)));
    assert_eq!(c.city_panel, CityPanel::Happy);
    assert_eq!(c.checkpoint().unwrap(), before_failed_load);
    edit(&mut c, "budget");
    key(&mut c, "Enter");
    assert!(c.city_open, "restored budget reopens its city");
    assert_eq!(c.city_panel, CityPanel::Info);
    assert_eq!(c.city_panel_page, 0);
    assert_eq!(c.checkpoint().unwrap(), saved);

    let mut fresh = f.client();
    button(&mut fresh, "Load");
    edit(&mut fresh, "budget");
    key(&mut fresh, "Enter");
    assert!(fresh.city_open);
    assert_eq!(fresh.city_panel, CityPanel::Info);
    assert_eq!(fresh.city_panel_page, 0);
    assert_eq!(fresh.checkpoint().unwrap(), saved);
}

#[test]
fn one_click_opens_an_own_city_and_a_second_is_no_click_in_its_window() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let city = c.view().unwrap().observation.cities[0].clone();
    let there = |c: &mut Client| {
        c.pan = (
            380. - f64::from(city.x) * 32.,
            390. - f64::from(city.y) * 16.,
        );
    };
    let before = c.checkpoint().unwrap();
    // Its roof and its ground.
    for y in [370., 390.] {
        there(&mut c);
        let first = c.receipts.len() as u64 + 1;
        input(&mut c, Input::Click { x: 380., y });
        assert!(c.city_open, "{}", c.status);
        assert_eq!(c.city.unwrap().slot, city.index);
        assert_eq!(c.frame().city_click, Some(first));
        for (x, first_click) in [(380., first), (500., first), (380., first + 999)] {
            let y = 300.;
            input(&mut c, Input::DoubleClick { x, y, first_click });
            assert!(c.city_open);
        }
        assert_eq!(before, c.checkpoint().unwrap(), "opening is read-only");
        key(&mut c, "Escape");
        assert!(!c.city_open);
    }
    there(&mut c);
    button(&mut c, "Choose production");
    let at = c
        .current_choices()
        .iter()
        .position(|(id, _)| {
            *id >= 0
                && c.loaded
                    .as_ref()
                    .unwrap()
                    .resources
                    .rules
                    .unit_role(*id as usize)
                    != Some(5)
        })
        .unwrap();
    arrows_to(&mut c, at);
    key(&mut c, "Enter");
    for _ in 0..40 {
        if c.view().unwrap().units.len() >= 2 {
            break;
        }
        end_round(&mut c);
    }
    assert!(c.view().unwrap().units.len() >= 2);
    c.pan = (
        380. - f64::from(city.x) * 32.,
        390. - f64::from(city.y) * 16.,
    );
    let before = c.checkpoint().unwrap();
    key(&mut c, "Escape");
    c.moving = false;
    input(&mut c, Input::Click { x: 380., y: 370. });
    assert!(c.city_open && c.modal.is_none());
    assert_eq!(before, c.checkpoint().unwrap());
}

#[test]
fn a_click_on_an_own_city_beside_the_waiting_unit_is_its_step() {
    let f = Fixture::new();
    let mut c = f.client();
    build_pair(&mut c);
    let city = c.view().unwrap().observation.cities[0].clone();
    let units = c.view().unwrap().units;
    for &u in &units {
        c.action(Action::Unit(u)).unwrap();
        let (dx, dy) = land_step(&c, u);
        c.step(dx, dy).unwrap();
    }
    end_round(&mut c);
    assert!(c.view().unwrap().city_info[0].present.is_empty());
    let actor = units[0];
    let p = point(&c, actor, -20.);
    click_point(&mut c, p);
    assert_eq!(c.active, Some(actor));
    assert!(c.moving && unit_at(&c, actor).moves_left > 0);
    let before = c.checkpoint().unwrap();
    let city_point = (
        c.pan.0 + f64::from(city.x) * 32. * c.zoom,
        c.pan.1 + f64::from(city.y) * 16. * c.zoom,
    );
    // Viewing, or with the mouse not to move units, the click opens the city.
    for (moving, mouse_move) in [(false, true), (true, false)] {
        (c.moving, c.options.mouse_move) = (moving, mouse_move);
        click_point(&mut c, city_point);
        assert!(c.city_open);
        key(&mut c, "Escape");
        assert_eq!(before, c.checkpoint().unwrap());
    }
    (c.moving, c.options.mouse_move) = (true, true);
    c.active = Some(actor);
    let u = unit_at(&c, actor);
    assert!(adjacent(
        &c.view().unwrap().observation,
        (u.x, u.y),
        (city.x, city.y)
    ));
    // As the original's direction pointer does (static `0x40e3b6`).
    click_point(&mut c, city_point);
    assert!(!c.city_open);
    assert_eq!(
        (unit_at(&c, actor).x, unit_at(&c, actor).y),
        (city.x, city.y)
    );
    assert_ne!(before, c.checkpoint().unwrap());
}

#[test]
fn city_list_previous_uses_the_visible_page_after_a_boundary_sale() {
    let f = Fixture::new();
    // Authored cheap, upkeep-free buildings make so many real completions
    // practical. No world or view is patched to fabricate the sale boundary.
    let file = f.0.join("Rules.txt");
    let mut rules = tot_kit::parse_rules(&fs::read_to_string(&file).unwrap());
    let improvements = rules.sections.get_mut("IMPROVE").unwrap();
    for row in 2..36 {
        improvements.rows[row][1] = "1".into();
        improvements.rows[row][2] = "0".into();
        improvements.raw_lines[row] = improvements.rows[row].join(", ");
    }
    fs::write(file, tot_kit::emit_rules(&rules)).unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    // One more than two pages hold.
    let full = 2 * IMPROVEMENT_ROWS + 1;
    while c.view().unwrap().city_info[0].improvements.len() < full {
        button(&mut c, "Choose production");
        let id = c
            .current_choices()
            .into_iter()
            .find(|(id, _)| (-35..=-2).contains(id))
            .unwrap()
            .0;
        c.action(Action::Choose(id)).unwrap();
        key(&mut c, "Enter");
        let count = c.view().unwrap().city_info[0].improvements.len();
        for _ in 0..30 {
            end_round(&mut c);
            if c.view().unwrap().city_info[0].improvements.len() > count {
                break;
            }
        }
        assert_eq!(c.view().unwrap().city_info[0].improvements.len(), count + 1);
    }
    open_city(&mut c);
    button(&mut c, "Improvements");
    button(&mut c, "Next page");
    button(&mut c, "Next page");
    assert_eq!(c.city_panel_page, 2);
    assert_eq!(c.city_panel_pages(), 3);
    let saved = c.checkpoint().unwrap();
    key(&mut c, "Ctrl+s");
    edit(&mut c, "paged");
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "paged");
    key(&mut c, "Enter");
    assert_eq!(c.city_panel, CityPanel::Improvements);
    assert_eq!(c.city_panel_page, 2, "open workspace retains list page");
    key(&mut c, "Escape");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "paged");
    key(&mut c, "Enter");
    assert!(!c.city_open);
    open_city(&mut c);
    assert_eq!(c.city_panel, CityPanel::Info);
    assert_eq!(c.city_panel_page, 0, "closed workspace discards old page");
    assert_eq!(c.checkpoint().unwrap(), saved);
    button(&mut c, "Improvements");
    button(&mut c, "Next page");
    button(&mut c, "Next page");
    let sale = c
        .buttons()
        .into_iter()
        .find(|b| matches!(b.action, Action::InspectSale(_, _)))
        .unwrap();
    click_point(&mut c, (sale.x + 3., sale.y + 3.));
    assert!(matches!(c.modal, Some(Modal::Sale { .. })));
    key(&mut c, "Enter");
    assert_eq!(c.view().unwrap().city_info[0].improvements.len(), full - 1);
    assert_eq!(c.city_panel_pages(), 2);
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::Text { text, .. } if text == "Page 2 of 2")));
    let before = c.checkpoint().unwrap();
    button(&mut c, "Previous page");
    assert_eq!(
        c.city_panel_page, 0,
        "one Previous click reaches the preceding visible page"
    );
    assert_eq!(before, c.checkpoint().unwrap());
}

/// So many improvements have room on a page of the city window.
const IMPROVEMENT_ROWS: usize = 7;

fn next_turn(c: &mut Client) {
    research(c);
    key(c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(c, "Enter");
    }
    ready(c);
}

#[test]
fn rates_dialog_moves_locks_applies_and_discards_without_engine_changes() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let before = c.checkpoint().unwrap();
    key(&mut c, "Shift+t");
    let Some(Modal::Rates { draft, cap, .. }) = c.modal.clone() else {
        panic!("{}", c.status)
    };
    assert_eq!((draft, cap), ([4, 0, 6], 6));
    // Escape discards the draft: no command, no revision, identical checkpoint.
    key(&mut c, "ArrowRight");
    assert!(matches!(c.modal, Some(Modal::Rates { draft, .. }) if draft == [5, 0, 5]));
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    assert_eq!(c.checkpoint().unwrap(), before);
    // A refused move (the other two shares locked) keeps the draft and says why.
    key(&mut c, "Shift+t");
    key(&mut c, "ArrowDown");
    key(&mut c, "l");
    key(&mut c, "ArrowDown");
    key(&mut c, "l");
    assert_eq!(c.rate_locks, [false, true, true]);
    key(&mut c, "ArrowUp");
    key(&mut c, "ArrowUp");
    key(&mut c, "ArrowRight");
    assert!(c.status.contains("locked"), "{}", c.status);
    assert!(matches!(c.modal, Some(Modal::Rates { draft, .. }) if draft == [4, 0, 6]));
    key(&mut c, "Escape");
    c.rate_locks = [false; 3];
    // Apply sends one validated command.
    key(&mut c, "Shift+t");
    key(&mut c, "ArrowRight");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    let r = c.view().unwrap().rates.unwrap();
    assert_eq!((r.tax, r.luxury, r.science), (5, 0, 5));
    // The draft shows an engine quote for the split it displays.
    key(&mut c, "Shift+t");
    key(&mut c, "ArrowDown");
    key(&mut c, "ArrowRight");
    let Some(Modal::Rates { draft, quote, .. }) = c.modal.clone() else {
        panic!()
    };
    let quote = quote.expect("quote follows the draft");
    assert_eq!(
        (quote.tax, quote.luxury, quote.science),
        (draft[0], draft[1], draft[2])
    );
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::Text{text,..} if text.starts_with("Treasury "))));
}

#[test]
fn revolution_cancel_confirm_chooser_review_and_reload() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let before = c.checkpoint().unwrap();
    key(&mut c, "Shift+r");
    assert!(matches!(c.modal, Some(Modal::Revolution)));
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    assert_eq!(c.checkpoint().unwrap(), before, "Cancel changes nothing");
    key(&mut c, "Shift+r");
    key(&mut c, "Enter");
    assert_eq!(c.view().unwrap().rates.unwrap().government, 0);
    key(&mut c, "Shift+r");
    assert!(c.status.contains("Already in Anarchy"), "{}", c.status);
    // The rate dialog stays available during Anarchy at its 60% cap.
    key(&mut c, "Shift+t");
    assert!(matches!(
        c.modal,
        Some(Modal::Rates {
            cap: 6,
            review: None,
            ..
        })
    ));
    key(&mut c, "Escape");
    for _ in 0..8 {
        if matches!(c.modal, Some(Modal::Government { .. })) {
            break;
        }
        next_turn(&mut c);
    }
    assert!(
        matches!(c.modal, Some(Modal::Government { .. })),
        "{}",
        c.status
    );
    // Required: Escape keeps it, a missing selection is refused, state is saved as pending.
    key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::Government { .. })));
    key(&mut c, "Enter");
    assert!(c.status.contains("Select a government"), "{}", c.status);
    assert!(!c.buttons().iter().any(|b| b.label.contains("Cancel")));
    button(&mut c, "Save game");
    edit(&mut c, "pending-government");
    key(&mut c, "Enter");
    button(&mut c, "Load game");
    edit(&mut c, "pending-government");
    key(&mut c, "Enter");
    assert!(
        matches!(c.modal, Some(Modal::Government { .. })),
        "reload reopens the chooser"
    );
    assert_eq!(
        c.current_choices(),
        vec![(1, "Despotism — each share up to 60%".to_string())]
    );
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    // Choosing opens the required review; Escape resets it and keeps it open.
    assert!(
        matches!(
            c.modal,
            Some(Modal::Rates {
                review: Some(_),
                ..
            })
        ),
        "{}",
        c.status
    );
    key(&mut c, "ArrowRight");
    key(&mut c, "Escape");
    assert!(
        matches!(c.modal, Some(Modal::Rates { review: Some(_), draft, opened, .. }) if draft == opened)
    );
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    let r = c.view().unwrap().rates.unwrap();
    assert_eq!(r.government, 1);
    assert!(c.view().unwrap().decision.is_none());
}

#[test]
fn science_advisor_sets_and_clears_the_goal_and_marks_the_suggestion() {
    let f = Fixture::new();
    let mut c = f.client();
    button(&mut c, "Start game");
    let Some(Decision::Research { available, .. }) = c.view().unwrap().decision else {
        panic!()
    };
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    key(&mut c, "F6");
    assert!(matches!(c.modal, Some(Modal::Science)));
    button(&mut c, "Set goal");
    assert!(matches!(c.modal, Some(Modal::Goal)));
    let goal = available[1];
    c.action(Action::Choose(goal as i32)).unwrap();
    key(&mut c, "Enter");
    assert_eq!(c.view().unwrap().goal, Some(goal), "{}", c.status);
    // The pending research prompt returns with the goal's step marked and pre-selected.
    assert!(matches!(c.modal, Some(Modal::Research)));
    assert_eq!(c.choice, Some(goal as i32));
    assert!(c
        .current_choices()
        .iter()
        .any(|(id, label)| *id == goal as i32 && label.ends_with("(suggested)")));
    key(&mut c, "Escape");
    key(&mut c, "F6");
    button(&mut c, "Clear goal");
    assert_eq!(c.view().unwrap().goal, None);
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
}

// Shared recorder for the real-input routes (`tools/check_*_route.{py,cjs}`).
pub(super) fn title(c: &Client) -> serde_json::Value {
    c.frame()
        .draws
        .iter()
        .find_map(|d| match d {
            // A question's small box has its title where the box is.
            Draw::Text { y, text, size, .. }
                if *size == style::TYPE_TITLE && (*y == 125. || c.asks()) =>
            {
                Some(text.clone().into())
            }
            _ => None,
        })
        .unwrap_or(serde_json::Value::Null)
}
pub(super) struct Rec(pub Vec<serde_json::Value>);
impl Rec {
    fn key(&mut self, c: &mut Client, k: &str) {
        key(c, k);
        self.0
            .push(serde_json::json!({"op":"key","key":k,"title":title(c)}));
    }
    fn button(&mut self, c: &mut Client, label: &str) {
        button(c, label);
        self.0
            .push(serde_json::json!({"op":"button","label":label,"title":title(c)}));
    }
    fn menu(&mut self, c: &mut Client, label: &str) {
        let button = c
            .buttons()
            .into_iter()
            .find(|b| b.label == label && matches!(b.action, Action::Menu(_)))
            .expect("menu title");
        input(
            c,
            Input::Click {
                x: button.x + 3.,
                y: button.y + 3.,
            },
        );
        self.0
            .push(serde_json::json!({"op":"button","label":label,"title":title(c)}));
    }
    fn entry(&mut self, c: &mut Client, name: &str) {
        edit(c, name);
        key(c, "Enter");
        self.0
            .push(serde_json::json!({"op":"entry","value":name,"title":title(c)}));
    }
    fn save(&mut self, c: &mut Client, name: &str) {
        self.key(c, "Ctrl+s");
        self.entry(c, name);
        self.0.push(serde_json::json!({"op":"compare","name":name}));
    }
    fn expect_text(&mut self, c: &Client, expected: &str) {
        assert!(
            c.frame()
                .draws
                .iter()
                .any(|d| matches!(d, Draw::Text { text, .. } if text == expected)),
            "missing text {expected:?}"
        );
        self.0
            .push(serde_json::json!({"op":"text","value":expected,"title":title(c)}));
    }
    fn research(&mut self, c: &mut Client) {
        research(c);
        self.0
            .push(serde_json::json!({"op":"research","title":title(c)}));
    }
    fn endturn(&mut self, c: &mut Client) {
        key(c, "Ctrl+n");
        if matches!(c.modal, Some(Modal::Confirm { .. })) {
            key(c, "Enter");
        }
        ready(c);
        self.0
            .push(serde_json::json!({"op":"endturn","title":title(c)}));
    }
}

/// Records the science/rates/government route for the real-input runners
/// (`tools/check_government_route.{py,cjs}`): each step carries the dialog title
/// that must be on screen afterwards, and every save is compared byte for byte.
#[test]
#[ignore = "install-backed recorded science/rates/government input route"]
fn generated_government_route() {
    let out = PathBuf::from(std::env::var("TOTENGINE_GOVERNMENT_OUT").expect("private output"));
    fs::create_dir_all(&out).unwrap();
    let home = std::env::var("CIVTOT_HOME").unwrap();
    let mut c = seeded_client(home.clone(), out.clone());
    start(&mut c);
    key(&mut c, "Ctrl+s");
    edit(&mut c, "govstart");
    key(&mut c, "Enter");
    // A fresh client loads the start state, exactly as each real client will.
    let mut c = seeded_client(home, out.clone());
    button(&mut c, "Load");
    edit(&mut c, "govstart");
    key(&mut c, "Enter");
    assert!(c.loaded.is_some(), "{}", c.status);
    let mut r = Rec(Vec::new());
    let read = |name: &str| fs::read(out.join(format!("{name}.cth"))).unwrap();
    // Rates: Escape discards, locked shares refuse a move, Enter applies.
    r.key(&mut c, "Shift+t");
    assert_eq!(title(&c), "Tax, luxury and science rates");
    r.key(&mut c, "ArrowRight");
    r.key(&mut c, "Escape");
    r.save(&mut c, "govdiscard");
    assert_eq!(read("govdiscard"), read("govstart"));
    r.key(&mut c, "Shift+t");
    for k in [
        "ArrowDown",
        "l",
        "ArrowDown",
        "l",
        "ArrowUp",
        "ArrowUp",
        "ArrowRight",
    ] {
        r.key(&mut c, k);
    }
    assert!(c.status.contains("locked"), "{}", c.status);
    // Locks outlive the dialog (session only): unlock both, then apply a move.
    for k in [
        "ArrowDown",
        "l",
        "ArrowDown",
        "l",
        "ArrowUp",
        "ArrowUp",
        "ArrowRight",
    ] {
        r.key(&mut c, k);
    }
    assert_eq!(c.rate_locks, [false; 3]);
    r.key(&mut c, "Enter");
    r.save(&mut c, "govrates");
    assert_ne!(read("govrates"), read("govstart"));
    // The advisor sets a goal that the checkpoint keeps.
    r.key(&mut c, "F6");
    r.button(&mut c, "Set goal…");
    r.key(&mut c, "ArrowDown");
    r.key(&mut c, "Enter");
    assert!(c.view().unwrap().goal.is_some(), "{}", c.status);
    r.key(&mut c, "Escape");
    r.save(&mut c, "govgoal");
    // Revolution: Cancel changes nothing, Yes starts Anarchy.
    r.key(&mut c, "Shift+r");
    assert_eq!(title(&c), "Revolution");
    r.key(&mut c, "Escape");
    r.save(&mut c, "govrevoltcancel");
    assert_eq!(read("govrevoltcancel"), read("govgoal"));
    r.key(&mut c, "Shift+r");
    r.key(&mut c, "Enter");
    r.save(&mut c, "govanarchy");
    for _ in 0..8 {
        if matches!(c.modal, Some(Modal::Government { .. })) {
            break;
        }
        r.research(&mut c);
        r.endturn(&mut c);
    }
    assert_eq!(title(&c), "Choose a government");
    // The chooser is required: Escape and an empty Enter keep it; reload restores it.
    r.key(&mut c, "Escape");
    r.key(&mut c, "Enter");
    r.button(&mut c, "Save game");
    r.entry(&mut c, "govchooser");
    r.0.push(serde_json::json!({"op":"compare","name":"govchooser"}));
    r.button(&mut c, "Load game");
    r.entry(&mut c, "govchooser");
    assert_eq!(title(&c), "Choose a government");
    r.key(&mut c, "ArrowDown");
    r.key(&mut c, "Enter");
    assert_eq!(title(&c), "Review your rates");
    r.key(&mut c, "ArrowRight");
    r.key(&mut c, "Escape");
    r.button(&mut c, "Save game");
    r.entry(&mut c, "govreview");
    r.0.push(serde_json::json!({"op":"compare","name":"govreview"}));
    r.button(&mut c, "Load game");
    r.entry(&mut c, "govreview");
    assert_eq!(title(&c), "Review your rates");
    r.key(&mut c, "Enter");
    assert_eq!(title(&c), serde_json::Value::Null);
    r.save(&mut c, "govfinal");
    assert_eq!(c.view().unwrap().rates.unwrap().government, 1);
    fs::write(
        out.join("route.json"),
        serde_json::to_vec_pretty(&r.0).unwrap(),
    )
    .unwrap();
}

#[test]
fn report_sorting_is_stable_numeric_and_text_aware() {
    use super::reports::{sort_table, Table, TableRow};
    let row = |name: &str, n: i64| TableRow {
        cells: vec![ledger::cell(name)],
        keys: vec![(0, name.to_lowercase()), (n, String::new())],
        ..Default::default()
    };
    let mut t = Table {
        headers: vec!["City".into(), "Size".into()],
        columns: vec![(0., 100.), (100., 40.)],
        row_h: 26.,
        rows: vec![
            row("beta", 9),
            row("Alpha", 10),
            row("gamma", 10),
            row("delta", 2),
        ],
        footer: vec![],
        side: vec![],
    };
    let names = |t: &Table| {
        t.rows
            .iter()
            .map(|r| ledger::said(&r.cells[0]))
            .collect::<Vec<_>>()
    };
    sort_table(&mut t, 0, false);
    assert_eq!(
        names(&t),
        ["Alpha", "beta", "delta", "gamma"],
        "case-insensitive text"
    );
    sort_table(&mut t, 1, true);
    // 10 sorts above 9 (numeric, not text); equal sizes keep their previous order.
    assert_eq!(names(&t), ["Alpha", "gamma", "beta", "delta"]);
    sort_table(&mut t, 9, false);
    assert_eq!(names(&t).len(), 4, "an out-of-range column clamps");
}

#[test]
fn public_reports_open_from_keys_and_list_the_whole_world() {
    let f = Fixture::new();
    let mut c = f.client();
    button(&mut c, "Start game");
    c.required();
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    founding(&mut c);
    let before = c.checkpoint().unwrap();
    let revision = c.view().unwrap().revision;
    let has = |c: &Client, s: &str| {
        c.frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Text{text,..} if text.contains(s)))
    };
    // F8: the own city is ranked first among the world's cities.
    key(&mut c, "F8");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::RankedCities,
            ..
        })
    ));
    assert!(has(&c, "Athena"), "ranked rows list the own city");
    assert!(has(&c, "(you)"), "the own civilization is marked");
    // Switching tabs inside the report reaches Score and Demographics.
    key(&mut c, "F9");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::Score,
            ..
        })
    ));
    assert!(has(&c, "Total Score: "), "one's own score first");
    key(&mut c, "v");
    assert!(has(&c, "Standard score = 3"), "native score formula footer");
    key(&mut c, "F11");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::Demographics,
            ..
        })
    ));
    // The original's thirteen lines, from the first to the last.
    for line in [
        "Approval Rating",
        "Population",
        "GNP",
        "Mfg. Goods",
        "Land Area",
        "Literacy",
        "Disease",
        "Pollution",
        "Life Expectancy",
        "Family Size",
        "Military Service",
        "Annual Income",
        "Productivity",
    ] {
        assert!(has(&c, line), "{line}");
    }
    // Opening the public families mutates nothing.
    assert_eq!(c.checkpoint().unwrap(), before);
    assert_eq!(c.view().unwrap().revision, revision);
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
}

#[test]
fn blocked_routes_give_a_visible_reason_during_required_choices() {
    let f = Fixture::new();
    let mut c = f.client();
    button(&mut c, "Start game");
    // The opening research choice is pending; the report and route keys are
    // refused, and the refusal must be VISIBLE (#283/#284: keys looked
    // "not connected" live because the status never changed).
    for k in ["F1", "F8", "F9", "F11", "F6"] {
        key(&mut c, k);
        assert!(
            c.status.contains("required choice"),
            "{k} refusal must be visible, status was: {}",
            c.status
        );
    }
    // Answer the choice; now the same keys work.
    c.required();
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    key(&mut c, "F8");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::RankedCities,
            ..
        })
    ));
    // With no choice pending, the toolbar Research button is not a dead
    // button: it shows the Science advisor (#292, live owner report).
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    button(&mut c, "Research");
    assert!(matches!(c.modal, Some(Modal::Science)), "{}", c.status);
}

#[test]
fn turn_feedback_banner_and_title_round() {
    let f = Fixture::new();
    let mut c = f.client();
    button(&mut c, "Start game");
    // The title, at the right end of the menu bar (layout B, #310), carries
    // the round once the game runs.
    let title = |c: &Client| {
        c.frame().draws.iter().find_map(|d| match d {
            Draw::Text { y, text, .. }
                if *y < chrome::MENU_H && text.starts_with("Original rules") =>
            {
                Some(text.clone())
            }
            _ => None,
        })
    };
    // The date reads as the original writes it (#330); the round follows the
    // title in the bar (the band carries the same date).
    assert_eq!(
        title(&c).as_deref(),
        Some("Original rules: 4000 B.C., turn 1")
    );
    let stage = c.stage_w;
    c.stage_w = 1600.;
    assert_eq!(
        title(&c).as_deref(),
        Some("Original rules: 4000 B.C., turn 1")
    );
    // An open box has the place of the strip.
    c.modal = None;
    c.stage_w = stage;
    // While the opponents run, the panel explains the wait (#283), and nothing lies on the map.
    c.advancing = true;
    let has = |c: &Client, s: &str| {
        let words = |d: &Draw| match d {
            Draw::Words { parts, .. } => parts.iter().any(|p| p.text.starts_with(s)),
            Draw::Text { text, .. } => text.starts_with(s),
            _ => false,
        };
        c.frame().draws.iter().any(words)
    };
    let mut c = f.client();
    start(&mut c);
    c.order(Command::EndTurn).unwrap();
    assert!(has(&c, "The others move"), "{:?}", c.panel_parts());
    assert!(!has(&c, "Opponents are moving"));
}

#[test]
fn setup_memory_round_trips_and_survives_garbage() {
    let f = Fixture::new();
    let saves = f.saves();
    let home = f.rules_root();
    // First client: change the choices, start a game, memory is written.
    let mut c = Client::new(home.to_string_lossy().into_owned(), saves.clone());
    c.civs = 6;
    c.difficulty = 4;
    c.size = 1;
    button(&mut c, "Start game");
    assert!(c.loaded.is_some(), "{}", c.status);
    let written = super::storage::load_setup_memory(&saves).unwrap();
    assert_eq!(written.format, "totengine-setup 1");
    assert_eq!(written.home, home.to_string_lossy());
    assert_eq!((written.civs, written.difficulty, written.size), (6, 4, 1));
    // Second client with no explicit home: setup is prefilled from memory.
    let c2 = Client::new(String::new(), saves.clone());
    assert_eq!(c2.home, home.to_string_lossy(), "ToT dir remembered");
    assert_eq!((c2.civs, c2.difficulty, c2.size), (6, 4, 1));
    // An explicit home still wins over memory (CIVTOT_HOME semantics).
    let c3 = Client::new("/elsewhere".into(), saves.clone());
    assert_eq!(c3.home, "/elsewhere");
    // Garbage or out-of-range memory falls back to the defaults, quietly.
    let path = super::storage::setup_memory_path(&saves).unwrap();
    std::fs::write(&path, b"{\"format\":\"nope\"}").unwrap();
    let c4 = Client::new(String::new(), saves.clone());
    assert_eq!(
        (c4.home.as_str(), c4.civs, c4.difficulty, c4.size),
        ("", 5, 2, 0)
    );
    std::fs::write(&path, b"not json at all").unwrap();
    let c5 = Client::new(String::new(), saves.clone());
    assert_eq!(c5.civs, 5);
}

#[test]
fn reports_open_switch_sort_drill_down_and_return_without_mutation() {
    let f = Fixture::new();
    let mut c = f.client();
    button(&mut c, "Start game");
    // A required choice keeps no report closed (the owner's report of 2026-12-31: the menus seemed dead).
    key(&mut c, "Escape");
    key(&mut c, "F1");
    assert!(
        matches!(c.modal, Some(Modal::Report { .. })),
        "{}",
        c.status
    );
    key(&mut c, "Escape");
    c.required();
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    // No city yet: an empty report says so and has nothing to open.
    key(&mut c, "F1");
    assert!(matches!(c.modal, Some(Modal::Report { .. })));
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::Text{text,..} if text == "Nothing to report yet.")));
    key(&mut c, "Enter");
    assert!(c.status.contains("Select a row"), "{}", c.status);
    key(&mut c, "Escape");
    founding(&mut c);
    let before = c.checkpoint().unwrap();
    let revision = c.view().unwrap().revision;
    key(&mut c, "F1");
    let title = |c: &Client| {
        c.frame().draws.iter().find_map(|d| match d {
            Draw::Text { y, text, size, .. } if (*y, *size) == (125., style::TYPE_TITLE) => {
                Some(text.clone())
            }
            _ => None,
        })
    };
    assert_eq!(title(&c).as_deref(), Some("City Status · 4000 B.C."));
    let has = |c: &Client, s: &str| {
        c.frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Text{text,..} if text.starts_with(s)))
    };
    assert!(has(&c, "Athena"), "own city row");
    key(&mut c, "F2");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::Defense,
            ..
        })
    ));
    // The Defense Minister's support and casualty lines (#202).
    assert!(has(&c, "Support: "), "support line under the Defense table");
    assert!(
        has(&c, "Lost in battle: nobody."),
        "the casualties, of which there are none"
    );
    let said = c.casualties_said(&[(2, 1), (3, 200)]);
    assert!(
        said.starts_with("Lost in battle: 201 units: 200 "),
        "{said}"
    );
    key(&mut c, "F4");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::Attitude,
            ..
        })
    ));
    assert!(has(&c, "Athena"), "attitude rows are own cities");
    key(&mut c, "F7");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::Wonders,
            ..
        })
    ));
    assert!(has(&c, "Nothing to report yet."), "no wonders at the start");
    key(&mut c, "F5");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::Trade,
            ..
        })
    ));
    assert!(has(&c, "Total: taxes"), "trade totals");
    // `S` and a header click sort; the same header flips direction.
    key(&mut c, "s");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            sort: 1,
            descending: false,
            ..
        })
    ));
    button(&mut c, "Tax");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            sort: 1,
            descending: true,
            ..
        })
    ));
    // A header can be focused and activated with the keyboard.
    let headers: Vec<_> = c.buttons().iter().map(|b| b.label.clone()).collect();
    assert!(
        headers.iter().any(|l| l.starts_with("Tax v")),
        "{headers:?}"
    );
    // Drill into the city and come back to the same report and sort.
    key(&mut c, "Enter");
    assert!(c.city_open && c.modal.is_none(), "{}", c.status);
    key(&mut c, "Escape");
    assert!(!c.city_open);
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::Trade,
            sort: 1,
            descending: true,
            ..
        })
    ));
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    // Defense has no city to open.
    key(&mut c, "F2");
    key(&mut c, "Enter");
    assert!(c.modal.is_none() && !c.city_open, "{}", c.status);
    // The toolbar button opens the same report; none of this changed the game.
    button(&mut c, "City Status");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::CityStatus,
            ..
        })
    ));
    key(&mut c, "Escape");
    assert_eq!(c.checkpoint().unwrap(), before);
    assert_eq!(c.view().unwrap().revision, revision);
}

/// Records the reports route (F1/F2/F5, sorting, city drill-down and return) for
/// the real-input runners; every inspection must leave the checkpoint unchanged.
#[test]
#[ignore = "install-backed recorded reports input route"]
fn generated_reports_route() {
    let out = PathBuf::from(std::env::var("TOTENGINE_REPORTS_OUT").expect("private output"));
    fs::create_dir_all(&out).unwrap();
    let home = std::env::var("CIVTOT_HOME").unwrap();
    let mut c = seeded_client(home.clone(), out.clone());
    start(&mut c);
    founding(&mut c);
    key(&mut c, "Ctrl+s");
    edit(&mut c, "repstart");
    key(&mut c, "Enter");
    let mut c = seeded_client(home, out.clone());
    button(&mut c, "Load");
    edit(&mut c, "repstart");
    key(&mut c, "Enter");
    assert!(c.loaded.is_some(), "{}", c.status);
    let mut r = Rec(Vec::new());
    r.key(&mut c, "F1");
    assert!(matches!(c.modal, Some(Modal::Report { .. })));
    r.key(&mut c, "F2");
    r.key(&mut c, "F4");
    r.key(&mut c, "F7");
    r.key(&mut c, "F5");
    r.key(&mut c, "s");
    r.button(&mut c, "Tax ^");
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::Trade,
            sort: 1,
            descending: true,
            ..
        })
    ));
    // Enter opens the selected city; Escape returns to the same report.
    r.key(&mut c, "Enter");
    assert_eq!(title(&c), serde_json::Value::Null);
    assert!(c.city_open);
    r.key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::Report { .. })));
    assert!(matches!(
        c.modal,
        Some(Modal::Report {
            family: ReportFamily::Trade,
            sort: 1,
            descending: true,
            ..
        })
    ));
    r.key(&mut c, "Escape");
    r.menu(&mut c, "Advisors");
    r.button(&mut c, "City Status");
    assert!(matches!(c.modal, Some(Modal::Report { .. })));
    r.key(&mut c, "Escape");
    r.save(&mut c, "repdone");
    let read = |n: &str| fs::read(out.join(format!("{n}.cth"))).unwrap();
    assert_eq!(read("repdone"), read("repstart"), "reports never mutate");
    fs::write(
        out.join("route.json"),
        serde_json::to_vec_pretty(&r.0).unwrap(),
    )
    .unwrap();
}

fn synthetic_pedia() -> String {
    // Authored for the tests; the real Describe.txt text is never committed.
    let mut text = String::from("; synthetic\r\n@ADVANCE_DESCRIPTIONS\r\n@@ADVANCE_INDEX\r\n");
    for id in 0..100 {
        text += &if id < 5 {
            format!("{id},\t; a{id}\r\n")
        } else {
            "-1,\r\n".into()
        };
    }
    text += "-2,\r\n";
    for n in 0..5 {
        text += &format!(
            "\r\n@@First topic {n}\r\n{}\r\n\r\nSecond paragraph {n}.\r\n",
            "word ".repeat(400)
        );
    }
    text +=
        "\r\n@CONCEPT_DESCRIPTIONS\r\n@@Idea one\r\nShort.\r\n\r\n@@Idea two\r\nAlso short.\r\n";
    text += "@This must be here to terminate search!!!\r\n";
    text
}

#[test]
fn civilopedia_wraps_text_and_has_the_rules_things_without_a_describe_file() {
    use super::pedia::wrap;
    assert_eq!(wrap("aa bb cc dd", 5), ["aa bb", "cc dd"]);
    assert_eq!(
        wrap("averyveryverylongword x", 5),
        ["averyveryverylongword", "x"]
    );
    assert!(wrap("   ", 10).is_empty());
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    button(&mut c, "Civilization Advances");
    assert!(matches!(c.modal, Some(Modal::Pedia { .. })), "{}", c.status);
    assert!(texts_of(&c).iter().any(|t| t == "Units"));
    assert!(!texts_of(&c).iter().any(|t| t.starts_with("Text from")));
}

#[test]
fn civilopedia_browses_reads_and_returns_without_touching_the_game() {
    let f = Fixture::new();
    fs::write(f.0.join("Describe.txt"), synthetic_pedia()).unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let before = c.checkpoint().unwrap();
    button(&mut c, "Civilization Advances");
    assert!(matches!(
        c.modal,
        Some(Modal::Pedia {
            section: 0,
            reading: false,
            ..
        })
    ));
    let shown = |c: &Client, s: &str| {
        c.frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Text{text,..} if text.starts_with(s)))
    };
    // By the Rules' name; the page has the text.
    let first = c.rules_entries("ADVANCE").unwrap()[0].1.clone();
    assert!(shown(&c, &first));
    key(&mut c, "Enter");
    assert!(shown(&c, "word word"));
    key(&mut c, "Escape");
    key(&mut c, "ArrowRight");
    assert!(!matches!(c.modal, Some(Modal::Pedia { section: 0, .. })));
    button(&mut c, "Concepts");
    assert!(matches!(c.modal, Some(Modal::Pedia { section: 6, .. })));
    assert!(
        !shown(&c, "Governments"),
        "only categories with entries appear"
    );
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(matches!(
        c.modal,
        Some(Modal::Pedia {
            reading: true,
            selected: 1,
            ..
        })
    ));
    assert!(shown(&c, "Idea two") && shown(&c, "Also short."));
    key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::Pedia { reading: false, .. })));
    // A tab click switches category; long entries scroll.
    button(&mut c, "Advances");
    key(&mut c, "Enter");
    key(&mut c, "PageDown");
    assert!(matches!(c.modal, Some(Modal::Pedia { scroll, .. }) if scroll > 0));
    key(&mut c, "Escape");
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    assert_eq!(c.checkpoint().unwrap(), before);
}

#[test]
fn research_help_describes_the_highlighted_advance_and_returns_to_the_choice() {
    let f = Fixture::new();
    fs::write(f.0.join("Describe.txt"), synthetic_pedia()).unwrap();
    let mut c = f.client();
    button(&mut c, "Start game");
    assert!(matches!(c.modal, Some(Modal::Research)));
    let before = c.checkpoint().unwrap();
    // Nothing is highlighted yet.
    button(&mut c, "Civilopedia");
    assert!(matches!(c.modal, Some(Modal::Research)));
    assert!(c.status.contains("Select a research topic"), "{}", c.status);
    key(&mut c, "ArrowDown");
    let chosen = c.choice;
    let origin = (c.page, c.focus_button);
    for back in ["Enter", "Escape"] {
        button(&mut c, "Civilopedia");
        assert!(
            matches!(
                c.modal,
                Some(Modal::Pedia {
                    reading: true,
                    section: 0,
                    ..
                })
            ),
            "{}",
            c.status
        );
        assert!(c
            .frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Text { text, .. } if text == "Text from Describe.txt")));
        key(&mut c, back);
        assert!(matches!(c.modal, Some(Modal::Research)));
        assert_eq!(
            c.choice, chosen,
            "the highlighted topic survives the lookup"
        );
        assert_eq!((c.page, c.focus_button), origin);
    }
    assert_eq!(c.checkpoint().unwrap(), before);
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert_eq!(c.status, "research-set");
}

/// Records the Civilopedia route (research help, category browsing, reading and
/// scrolling, Esc paths) for the real-input runners against the installed text.
#[test]
#[ignore = "install-backed recorded Civilopedia input route"]
fn generated_pedia_route() {
    let out = PathBuf::from(std::env::var("TOTENGINE_PEDIA_OUT").expect("private output"));
    fs::create_dir_all(&out).unwrap();
    let home = std::env::var("CIVTOT_HOME").unwrap();
    let mut c = seeded_client(home.clone(), out.clone());
    button(&mut c, "Start game");
    assert!(matches!(c.modal, Some(Modal::Research)));
    button(&mut c, "Save game");
    edit(&mut c, "pedstart");
    key(&mut c, "Enter");
    let mut c = seeded_client(home, out.clone());
    button(&mut c, "Load");
    edit(&mut c, "pedstart");
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Research)), "{}", c.status);
    assert!(
        c.loaded.as_ref().unwrap().resources.pedia.is_some(),
        "the install's Describe.txt must load"
    );
    let mut r = Rec(Vec::new());
    // Research help describes the highlighted advance and returns to the choice.
    r.key(&mut c, "ArrowDown");
    r.button(&mut c, "Civilopedia");
    assert_eq!(title(&c), "Civilopedia");
    assert!(matches!(c.modal, Some(Modal::Pedia { reading: true, .. })));
    r.key(&mut c, "Escape");
    assert_eq!(title(&c), "Choose research");
    r.key(&mut c, "Enter");
    assert_eq!(title(&c), serde_json::Value::Null);
    // The main lookup: categories, reading, scrolling, back.
    r.menu(&mut c, "Civilopedia");
    r.button(&mut c, "Civilization Advances");
    assert_eq!(title(&c), "Civilopedia");
    r.key(&mut c, "ArrowRight");
    r.key(&mut c, "ArrowRight");
    r.key(&mut c, "ArrowDown");
    r.key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Pedia { reading: true, .. })));
    r.key(&mut c, "PageDown");
    r.key(&mut c, "Escape");
    r.key(&mut c, "Escape");
    assert_eq!(title(&c), serde_json::Value::Null);
    r.save(&mut c, "pedend");
    fs::write(
        out.join("route.json"),
        serde_json::to_vec_pretty(&r.0).unwrap(),
    )
    .unwrap();
}

/// A private scenario fixture with authored reference text and a long list.
#[test]
#[ignore = "private install copy required for the real-input scenario reference route"]
fn scenario_pedia_route() {
    let out = PathBuf::from(std::env::var("TOTENGINE_PEDIA_OUT").expect("private output"));
    fs::create_dir_all(&out).unwrap();
    let home = std::env::var("CIVTOT_HOME").expect("private copied install");
    let profile = Path::new(&home).join("Scenario/AuthorReference");
    fs::create_dir_all(profile.parent().unwrap()).unwrap();
    fs::create_dir(&profile).unwrap();
    let mut save = engine::tests_support::synthetic_save_bytes();
    let human = tot_kit::OFF_CIV_PROPS + 3348;
    let human_research = human + 18;
    save[human_research..human_research + 2].copy_from_slice(&(-1i16).to_le_bytes());
    save[human + 29] = 1;
    // This fixture ends with eight 92-byte city records.
    let city = save.len() - 8 * 92;
    save[city..city + 2].copy_from_slice(&2u16.to_le_bytes());
    save[city + 34..city + 50].fill(0);
    let city_name = b"Reference Grove";
    save[city + 34..city + 34 + city_name.len()].copy_from_slice(city_name);
    save[city + 86..city + 90].copy_from_slice(&1u32.to_le_bytes());
    fs::write(profile.join("Info.sav"), save).unwrap();
    let mut describe = String::from("@ADVANCE_DESCRIPTIONS\n@@ADVANCE_INDEX\n");
    for id in 0..100 {
        describe.push_str(&format!("{},\n", id % 13));
    }
    describe.push_str("-2,\n");
    for id in 0..13 {
        describe.push_str(&format!(
            "\n@@Scenario topic {id}\nAuthored scenario reference.\n\n{}\n",
            "word ".repeat(400)
        ));
    }
    describe.push_str("@This must be here to terminate search!!!\n");
    fs::write(profile.join("Describe.txt"), describe).unwrap();
    let (resources, files) =
        Resources::load_scenario(Path::new(&home), "Scenario/AuthorReference/Info.sav").unwrap();
    let identity = resources.scenario_identity();
    let initial = HumanSession::scenario_initialized_current(
        engine::human::ScenarioInput {
            path: &files.path,
            snapshot: &files.bytes,
            rules: resources.rules,
            events: files.events.first.map(engine::events::EventEngine::new),
        },
        1,
        engine::campaign::AiPolicy::BuiltIn1,
        7,
        &identity,
    )
    .unwrap();
    storage::save(&out, "pedstart", &initial.checkpoint(&identity)).unwrap();
    let mut c = seeded_client(home, out.clone());
    button(&mut c, "Load");
    edit(&mut c, "pedstart");
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Research)), "{}", c.status);
    let start = c.checkpoint().unwrap();
    let source = "Text from Scenario/AuthorReference/Describe.txt";
    let mut r = Rec(Vec::new());
    r.key(&mut c, "ArrowDown");
    let choice = c.choice;
    r.button(&mut c, "Civilopedia");
    r.expect_text(&c, source);
    r.expect_text(&c, "Authored scenario reference.");
    r.key(&mut c, "PageDown");
    assert!(matches!(c.modal, Some(Modal::Pedia { scroll, .. }) if scroll > 0));
    r.key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Research)));
    assert_eq!(c.choice, choice);
    r.button(&mut c, "Save game");
    r.entry(&mut c, "pedpending");
    r.0.push(serde_json::json!({"op":"compare","name":"pedpending"}));
    assert_eq!(c.checkpoint().unwrap(), start);
    r.key(&mut c, "ArrowDown");
    r.key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    let before_browse = c.checkpoint().unwrap();
    r.menu(&mut c, "Civilopedia");
    r.button(&mut c, "Civilization Advances");
    r.key(&mut c, "PageDown");
    r.expect_text(&c, "Scenario topic 12");
    r.key(&mut c, "Enter");
    assert!(matches!(
        c.modal,
        Some(Modal::Pedia {
            reading: true,
            selected: 12,
            ..
        })
    ));
    r.expect_text(&c, source);
    r.key(&mut c, "Escape");
    r.expect_text(&c, "Scenario topic 12");
    r.key(&mut c, "Escape");
    r.save(&mut c, "pedbrowsed");
    assert_eq!(c.checkpoint().unwrap(), before_browse);
    r.key(&mut c, "F1");
    r.expect_text(&c, "Reference Grove");
    r.key(&mut c, "s");
    r.key(&mut c, "Enter");
    assert!(c.city_open);
    r.key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::Report { sort: 1, .. })));
    r.expect_text(&c, "Reference Grove");
    r.key(&mut c, "Escape");
    r.save(&mut c, "pedreports");
    assert_eq!(c.checkpoint().unwrap(), before_browse);
    r.key(&mut c, "Ctrl+l");
    r.entry(&mut c, "pedpending");
    r.key(&mut c, "ArrowDown");
    r.button(&mut c, "Civilopedia");
    r.expect_text(&c, source);
    r.key(&mut c, "Escape");
    assert_eq!(c.checkpoint().unwrap(), start);
    r.key(&mut c, "Escape");
    assert!(c.modal.is_none());
    fs::write(
        out.join("route.json"),
        serde_json::to_vec_pretty(&r.0).unwrap(),
    )
    .unwrap();
}

#[test]
fn toolbar_cities_opens_a_city_window_or_explains_why_not() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    // No cities yet: a visible notice, not a silent status line (#292).
    let before = c.checkpoint().unwrap();
    button(&mut c, "Cities");
    assert!(
        matches!(
            &c.modal,
            Some(Modal::Notice {
                title: "Cities",
                ..
            })
        ),
        "{}",
        c.status
    );
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::Text{text,..} if text == "You have no cities yet.")));
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    assert_eq!(c.checkpoint().unwrap(), before, "the notice is inert");
    // With a city, Cities opens that city's window directly.
    founding(&mut c);
    assert!(!c.city_open);
    let snapshot = c.checkpoint().unwrap();
    button(&mut c, "Cities");
    assert!(c.city_open, "{}", c.status);
    assert_eq!(c.city, Some(c.view().unwrap().cities[0]));
    assert_eq!(c.checkpoint().unwrap(), snapshot, "opening is inert");
}

#[test]
fn keyboard_help_opens_from_map_button_and_city_and_is_inert() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let before = c.checkpoint().unwrap();
    let shows = |c: &Client, s: &str| {
        c.frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Text{text,..} if text == s))
    };
    key(&mut c, "?");
    assert!(matches!(c.modal, Some(Modal::Help)), "{}", c.status);
    assert!(shows(&c, "Keys"));
    assert!(shows(&c, "City Status"));
    assert!(shows(&c, "This help (our addition)"));
    // Every help row, both columns, is drawn inside the 768-high canvas (#742) and clear of the dialog's buttons, which are drawn over the rows (#743).
    // A row's text box is its estimated width by a line of 1.2 times the font size.
    let draws = c.frame().draws;
    let buttons = c.buttons();
    assert_eq!(buttons.len(), 2, "both Close buttons");
    let mut last: std::collections::BTreeMap<i64, f64> = Default::default();
    for (key, meaning) in super::routes::HELP.iter().flat_map(|rows| rows.iter()) {
        for label in [key, meaning] {
            if label.is_empty() {
                continue;
            }
            let mut found = 0;
            for d in &draws {
                let Draw::Text {
                    x, y, text, size, ..
                } = d
                else {
                    continue;
                };
                if text != label || *size != style::TYPE_SMALL {
                    continue;
                }
                found += 1;
                let (w, h) = (
                    text.chars().count() as f64 * 0.54 * f64::from(*size),
                    1.2 * f64::from(*size),
                );
                assert!(
                    *x >= 0. && x + w <= 1024. && *y >= 0. && y + h <= 768.,
                    "{label} at ({x}, {y}) leaves the canvas"
                );
                for b in &buttons {
                    assert!(
                        x + w <= b.x || b.x + b.w <= *x || y + h <= b.y || b.y + b.h <= *y,
                        "{label} at ({x}, {y}) is under the button at ({}, {})",
                        b.x,
                        b.y
                    );
                }
            }
            assert!(found > 0, "{label} is drawn");
        }
    }
    // Rows of one column do not run into each other.
    for d in &draws {
        if let Draw::Text { x, y, size, .. } = d {
            if *size == style::TYPE_SMALL && (*x == 212. || *x == 517.) && *y >= 150. {
                if let Some(above) = last.insert(*x as i64, *y) {
                    assert!(y - above >= f64::from(*size), "rows at {above} and {y}");
                }
            }
        }
    }
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    button(&mut c, "Keys");
    assert!(matches!(c.modal, Some(Modal::Help)));
    key(&mut c, "Enter");
    assert!(c.modal.is_none());
    assert_eq!(c.checkpoint().unwrap(), before, "help is inert");
    founding(&mut c);
    open_city(&mut c);
    assert!(c.city_open);
    key(&mut c, "?");
    assert!(matches!(c.modal, Some(Modal::Help)));
    key(&mut c, "Escape");
    assert!(c.modal.is_none() && c.city_open);
}

#[test]
fn notice_log_keeps_each_turn_once_with_an_inert_overlay_and_paged_dialog() {
    let f = Fixture::new();
    let mut c = f.client();
    unlisted(&mut c);
    // The overlay is an opt-in enhancement (#284), off by default.
    assert!(!c.enhancements.notice_overlay);
    c.enhancements.notice_overlay = true;
    start(&mut c);
    founding(&mut c);
    let shows = |c: &Client, s: &str| {
        c.frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Text{text,..} if text.starts_with(s)))
    };
    assert!(c.notice_log.is_empty());
    assert!(!shows(&c, "Turn 1 — new messages"));
    // Play until the engine reports notices (growth, production, discovery).
    for _ in 0..30 {
        research(&mut c);
        if c.modal.is_some() {
            key(&mut c, "Escape");
        }
        key(&mut c, "Ctrl+n");
        if matches!(c.modal, Some(Modal::Confirm { .. })) {
            key(&mut c, "Enter");
        }
        ready(&mut c);
        if !c.notice_log.is_empty() {
            break;
        }
    }
    assert!(!c.notice_log.is_empty(), "no notices in 30 turns");
    let turn = c.notice_turn.unwrap();
    let logged = c.notice_log.len();
    // Visible as an overlay on the map, and logged once however often the
    // client handles input during the same turn.
    research(&mut c);
    assert!(
        c.modal.is_some() || shows(&c, &format!("Turn {turn} — new messages")),
        "overlay missing"
    );
    if c.modal.is_some() {
        key(&mut c, "Escape");
    }
    key(&mut c, "c");
    key(&mut c, "c");
    assert_eq!(c.notice_log.len(), logged, "a turn is logged once");
    let before = c.checkpoint().unwrap();
    // A click on the overlay body dismisses it and is never a map order.
    if c.notice_overlay() {
        let (_, (x, y, _, _)) = c.notice_overlay_rect();
        input(
            &mut c,
            Input::Click {
                x: x + 30.,
                y: y + 20.,
            },
        );
        assert!(!c.notice_overlay());
    }
    // The log dialog lists the entries newest first.
    button(&mut c, &format!("Messages ({logged})"));
    assert!(matches!(c.modal, Some(Modal::Messages)));
    assert!(shows(&c, &format!("Turn {turn}")));
    assert!(shows(&c, &c.notice_log.last().unwrap().1.clone()));
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "messages are presentation-only"
    );
    // A new game starts an empty log.
    c.reset_notices();
    assert!(c.notice_log.is_empty() && !c.notice_overlay());
}

#[test]
fn enhancements_default_off_toggle_persist_and_never_touch_the_game() {
    let f = Fixture::new();
    let mut c = f.client();
    assert!(!c.enhancements.notice_overlay);
    assert!(!c.enhancements.confirm_moves);
    let shows = |c: &Client, s: &str| {
        c.frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Text{text,..} if text.starts_with(s)))
    };
    // Reachable from the setup screen, before any game exists.
    button(&mut c, "Enhancements…");
    assert!(matches!(c.modal, Some(Modal::Settings)));
    assert!(shows(&c, "Lists a turn's new notices"));
    button(&mut c, "[ ] Confirm every move");
    assert!(c.enhancements.confirm_moves, "{}", c.status);
    assert!(shows(&c, "[x] Confirm every move"));
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    // Persisted beside the saves: a second client sees the same choice.
    let c2 = f.client();
    assert!(c2.enhancements.confirm_moves);
    assert!(!c2.enhancements.notice_overlay);
    // In game: Settings replaces the old bottom-bar toggle and is inert.
    start(&mut c);
    let before = c.checkpoint().unwrap();
    button(&mut c, "Settings");
    assert!(matches!(c.modal, Some(Modal::Settings)));
    button(&mut c, "[ ] New-messages overlay on the map");
    button(&mut c, "[x] Confirm every move");
    assert!(c.enhancements.notice_overlay && !c.enhancements.confirm_moves);
    key(&mut c, "Escape");
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "enhancements never reach the game"
    );
    // Garbage on disk means "all off", never a failed start.
    let path = super::storage::enhancements_path(&c.saves).unwrap();
    fs::write(&path, b"{not json").unwrap();
    let c3 = f.client();
    assert!(!c3.enhancements.notice_overlay && !c3.enhancements.confirm_moves);
}

#[test]
fn mouse_wheel_scrolls_lists_only_and_never_touches_the_game() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let wheel = |c: &mut Client, x: f64, delta: i32| input(c, Input::Wheel { x, y: 300., delta });
    // Over the map the wheel does nothing: no pan, no selection, no order.
    let before = c.checkpoint().unwrap();
    let (pan, frame) = (c.pan, c.frame().draws.len());
    wheel(&mut c, 300., 1);
    wheel(&mut c, 300., -1);
    assert_eq!((c.pan, c.frame().draws.len()), (pan, frame));
    assert_eq!(c.checkpoint().unwrap(), before);
    // More than one page of checkpoints now pages, by buttons and wheel.
    for n in 0..=LOAD_ROWS {
        key(&mut c, "Ctrl+s");
        edit(&mut c, &format!("wheel{n:02}"));
        key(&mut c, "Enter");
        assert!(c.modal.is_none(), "{}", c.status);
    }
    key(&mut c, "Ctrl+l");
    let slots = |c: &Client| {
        c.buttons()
            .into_iter()
            .filter(|b| matches!(b.action, Action::Slot(_)))
            .count()
    };
    assert_eq!(slots(&c), LOAD_ROWS);
    assert!(c.buttons().iter().any(|b| b.label == "Next page"));
    wheel(&mut c, 400., 1);
    assert_eq!(c.page, 1);
    assert!(slots(&c) >= 1);
    wheel(&mut c, 400., 5);
    assert_eq!(c.page, 1, "the wheel stops at the last page");
    wheel(&mut c, 400., -1);
    assert_eq!(c.page, 0);
    key(&mut c, "Escape");
    // The Civilopedia list moves one page per notch (it needs the
    // install's Describe.txt, which the asset-free fixture lacks).
    button(&mut c, "Civilization Advances");
    if c.modal.is_some() {
        wheel(&mut c, 400., 1);
        assert!(matches!(c.modal, Some(Modal::Pedia { selected, .. }) if selected > 0));
        wheel(&mut c, 400., -1);
        assert!(matches!(c.modal, Some(Modal::Pedia { selected: 0, .. })));
        key(&mut c, "Escape");
    }
    // In the city window only the panel scrolls; one page stays put.
    open_city(&mut c);
    wheel(&mut c, 300., 1);
    wheel(&mut c, 900., 1);
    assert_eq!(c.city_panel_page, 0);
    assert!(c.city_open);
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "the wheel is presentation-only"
    );
}

#[test]
fn city_panel_lists_sort_by_presentation_order_only() {
    use super::city_panels::CitySort;
    use engine::city_info::CityUnitInfo;
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    open_city(&mut c);
    let before = c.checkpoint().unwrap();
    let sort_label = |c: &Client| {
        c.buttons()
            .into_iter()
            .find(|b| matches!(b.action, Action::CityPanelSort(_)))
            .map(|b| b.label)
    };
    button(&mut c, "Support");
    assert_eq!(sort_label(&c).as_deref(), Some("Sort: listed"));
    for want in ["Sort: name", "Sort: shields", "Sort: food", "Sort: listed"] {
        c.action(Action::CityPanelSort(false)).unwrap();
        assert_eq!(sort_label(&c).as_deref(), Some(want));
    }
    button(&mut c, "Improvements");
    assert_eq!(sort_label(&c).as_deref(), Some("Sort: listed"));
    c.action(Action::CityPanelSort(false)).unwrap();
    c.action(Action::CityPanelSort(false)).unwrap();
    assert_eq!(sort_label(&c).as_deref(), Some("Sort: upkeep"));
    button(&mut c, "Happy");
    assert_eq!(sort_label(&c), None, "Happy has no list to sort");
    assert_eq!(c.checkpoint().unwrap(), before, "sorting issues no order");
    // Numeric orders put the largest first; ties keep the listed order.
    let unit = |slot, shields, food| CityUnitInfo {
        slot,
        id: slot as u32,
        type_id: 0,
        position: (0, 0),
        shields: Some(shields),
        food: Some(food),
    };
    let units = [unit(1, 0, 1), unit(2, 1, 0), unit(3, 1, 1)];
    let order =
        |c: &Client| -> Vec<usize> { c.sorted_units(&units).iter().map(|u| u.slot).collect() };
    button(&mut c, "Support");
    assert_eq!(order(&c), [1, 2, 3]);
    c.city_panel_sort = CitySort::Shields;
    assert_eq!(order(&c), [2, 3, 1]);
    c.city_panel_sort = CitySort::Food;
    assert_eq!(order(&c), [1, 3, 2]);
    c.city_panel_sort = CitySort::Name;
    assert_eq!(order(&c), [1, 2, 3], "same names keep the listed order");
}

#[test]
fn map_tooltips_are_opt_in_describe_the_filtered_view_and_never_touch_the_game() {
    use super::tips::moves_text;
    assert_eq!(
        [
            moves_text(3, 3),
            moves_text(4, 3),
            moves_text(2, 3),
            moves_text(0, 3),
            moves_text(5, 4),
            moves_text(5, 15),
            moves_text(25, 15),
            moves_text(30, 15)
        ],
        ["1", "1 1/3", "2/3", "0", "1 1/4", "1/3", "1 2/3", "2"]
    );
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    // Off by default: without the path of a waiting unit the frame carries no tips and serializes none.
    assert!(!c.enhancements.map_tooltips);
    c.enhancements.hide_path = true;
    assert_eq!(on_the_map(&c).len(), 0);
    let before = c.checkpoint().unwrap();
    button(&mut c, "Settings");
    button(&mut c, "[ ] Map tooltips");
    assert!(c.enhancements.map_tooltips);
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    let v = c.view().unwrap();
    let own = v
        .observation
        .units
        .iter()
        .find(|u| u.owner == v.observation.civ)
        .unwrap()
        .clone();
    let frame = c.frame();
    assert!(!frame.tips.is_empty());
    let (px, py) = (
        c.pan.0 + f64::from(own.x) * 32. * c.zoom,
        c.pan.1 + f64::from(own.y) * 16. * c.zoom,
    );
    let lines = |t: &Tip| -> Vec<String> {
        t.draws
            .iter()
            .filter_map(|d| match d {
                Draw::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    };
    // Both the unit sprite (above the tile) and the tile diamond describe it.
    for (x, y) in [(px, py - 30.), (px + 20., py)] {
        let tip = tip_at(&frame.tips, x, y).expect("tip under the unit");
        let text = lines(tip);
        assert!(
            text[0].ends_with(&format!("({}, {})", own.x, own.y)),
            "{text:?}"
        );
        assert!(
            text.iter()
                .any(|l| l.contains(" · no orders · ") && l.ends_with(" move")),
            "{text:?}"
        );
        assert!(!text.iter().any(|l| l.contains('#')), "{text:?}");
    }
    // Every tip is a known tile and its box stays on the map.
    for t in on_the_map(&c) {
        for d in &t.draws {
            if let Draw::Rect { x, y, w, h, .. } = d {
                let (mx, my, mw, mh) = c.map_rect();
                assert!(*x >= mx - 1. && x + w <= mx + mw && *y >= my && y + h <= my + mh);
            }
        }
    }
    let o = &v.observation;
    let unknown = o.seen.iter().position(Option::is_none).unwrap();
    let uy = (unknown / (usize::from(o.w2) / 2)) as u16;
    let ux = ((unknown % (usize::from(o.w2) / 2)) * 2) as u16 + (uy & 1);
    assert!(
        c.tip_lines(&v, ux, uy).is_none(),
        "unknown tiles have no tip"
    );
    // Dialogs and the city window hide the map tips.
    button(&mut c, "Settings");
    assert!(c.frame().tips.is_empty());
    key(&mut c, "Escape");
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "tooltips are presentation-only"
    );
    founding(&mut c);
    open_city(&mut c);
    // Only the city's own, which say what its figures are made of.
    let own = serde_json::to_string(&c.city_tips(&c.view().unwrap())).unwrap();
    assert_eq!(serde_json::to_string(&c.frame().tips).unwrap(), own);
    assert!(!own.contains("size 1") && !own.contains("\"diamond\":true"));
    key(&mut c, "Escape");
    let city = c.frame();
    let tip = tip_at(&city.tips, px, py - 30.).expect("city tip");
    assert!(lines(tip)
        .iter()
        .any(|l| l.starts_with("Athena · size 1 · yours")));
    // A file from before the option existed still loads, with it off.
    let saved = storage::load_enhancements(&f.saves());
    assert!(saved.map_tooltips);
    let path = storage::enhancements_path(&f.saves()).unwrap();
    std::fs::write(
        &path,
        br#"{"format":"totengine-enhancements 1","notice_overlay":false,"confirm_moves":false}"#,
    )
    .unwrap();
    assert!(!storage::load_enhancements(&f.saves()).map_tooltips);
}

#[test]
fn path_preview_is_on_from_the_start_knowledge_bounded_and_never_touches_the_game() {
    use super::paths::{logical, plan, stored};
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    // It is on from the start (owner, 2026-12-31); switched off it stays so, in the file too.
    assert!(!c.enhancements.hide_path);
    c.toggle_enhancement(Enhancement::PathPreview);
    assert!(
        storage::load_enhancements(&f.saves()).hide_path,
        "{}",
        c.status
    );
    assert!(c.frame().route.is_empty());
    let before = c.checkpoint().unwrap();
    let revision = c.revision;
    button(&mut c, "Settings");
    button(&mut c, "[ ] Path preview with turn counts");
    assert!(!c.enhancements.hide_path && !c.enhancements.map_tooltips);
    key(&mut c, "Escape");
    let v = c.view().unwrap();
    let o = v.observation.clone();
    let active = c.active.expect("a unit is selected to move");
    let unit = o
        .units
        .iter()
        .find(|u| u.index == active.slot)
        .unwrap()
        .clone();
    let rules = c.loaded.as_ref().unwrap().resources.rules.clone();

    // Search rules on a controlled copy of the view: every tile known, flat
    // land of move cost 1, the unit with one full move (three thirds).
    let flat = (0..rules.base_terrain_names().len())
        .find(|&t| t != 10 && rules.terrain_move_cost(t) == Some(1))
        .unwrap() as u8;
    let mut w = o.clone();
    for t in w.seen.iter_mut() {
        *t = Some(engine::player::TileView {
            terrain: flat,
            river: false,
            special: false,
            road: false,
            rail: false,
        });
    }
    w.units.retain(|u| u.owner == w.civ);
    w.cities.clear();
    let mut u = unit.clone();
    (u.x, u.y, u.moves_left) = (20, 20, 3);
    assert_eq!(rules.unit_move(u.type_id as usize), Some(1), "Settlers");
    let half = usize::from(w.w2) / 2;
    let at = |p: &super::paths::Plan, x: u16, y: u16| {
        p.reach[usize::from(y) * half + usize::from(x) / 2]
    };
    let p = plan(&rules, &w, &u);
    assert_eq!(at(&p, 22, 20).unwrap().turns, 0, "one step this turn");
    assert_eq!(at(&p, 24, 20).unwrap().turns, 1);
    assert_eq!(
        at(&p, 30, 20).unwrap().turns,
        4,
        "five steps, four turn ends"
    );
    // The route walks back to the unit along parents.
    let mut steps = 0;
    let mut i = stored(&w, 30, 20);
    while let Some(parent) = p.reach[i].unwrap().parent {
        i = parent;
        steps += 1;
    }
    assert_eq!((i, steps), (p.origin, 5));
    // Roads: three tiles per move; railroad: free.
    for t in w.seen.iter_mut().flatten() {
        t.road = true;
    }
    let p = plan(&rules, &w, &u);
    assert_eq!(at(&p, 26, 20).unwrap().turns, 0);
    assert_eq!(at(&p, 28, 20).unwrap().turns, 1);
    for t in w.seen.iter_mut().flatten() {
        t.rail = true;
    }
    assert_eq!(at(&plan(&rules, &w, &u), 60, 20).unwrap().turns, 0);
    for t in w.seen.iter_mut().flatten() {
        (t.road, t.rail) = (false, false);
    }
    // Unknown tiles and ocean wall the land unit in; a gap lets it through.
    for i in 0..w.seen.len() {
        let (x, _) = logical(&w, i);
        if x == 24 || x == 25 {
            w.seen[i] = None;
        }
    }
    // On a wrapping world the route goes round through the seam (#565);
    // the knowledge bound is checked on a flat one.
    assert!(w.wraps);
    assert!(
        at(&plan(&rules, &w, &u), 30, 20).is_some(),
        "the unknown column can be passed round through the seam"
    );
    w.wraps = false;
    let p = plan(&rules, &w, &u);
    assert!(at(&p, 30, 20).is_none(), "unknown column blocks");
    for i in 0..w.seen.len() {
        let (x, y) = logical(&w, i);
        if x == 24 || x == 25 {
            w.seen[i] = Some(engine::player::TileView {
                terrain: if y == 22 { flat } else { 10 },
                river: false,
                special: false,
                road: false,
                rail: false,
            });
        }
    }
    let gap = at(&plan(&rules, &w, &u), 30, 20).expect("around through the gap");
    assert!(gap.turns > 4);
    // A visible foreign unit blocks its tile, and no step goes from one tile
    // next to it to another: the original refuses it (`0x54ccd3`, #803).
    let mut z = w.clone();
    for t in z.seen.iter_mut() {
        if t.is_none() || t.unwrap().terrain == 10 {
            *t = w.seen[stored(&w, 20, 20)];
        }
    }
    u.moves_left = 9;
    let free = at(&plan(&rules, &z, &u), 24, 20).unwrap();
    assert_eq!((free.turns, free.left), (0, 3));
    let mut enemy = u.clone();
    (enemy.owner, enemy.x, enemy.y) = (z.civ % 7 + 1, 23, 19);
    z.units.push(enemy);
    let p = plan(&rules, &z, &u);
    assert!(at(&p, 23, 19).is_none(), "foreign unit tile is not a route");
    let zoc = at(&p, 24, 20).unwrap();
    assert_eq!(
        (zoc.turns, zoc.left),
        (1, 0),
        "four tiles round the zone instead of two through it"
    );
    // A road needs one at both ends; a river needs a diagonal step.
    let here = stored(&w, 20, 20);
    for (dest, from_too, left) in [((22, 20), false, 6), ((22, 20), true, 8)] {
        let mut r = z.clone();
        r.units.retain(|f| f.owner == r.civ);
        let there = stored(&w, dest.0, dest.1);
        r.seen[there].as_mut().unwrap().road = true;
        r.seen[here].as_mut().unwrap().road = from_too;
        assert_eq!(
            at(&plan(&rules, &r, &u), dest.0, dest.1).unwrap().left,
            left
        );
    }
    for (dest, left) in [((21, 21), 8), ((22, 20), 6)] {
        let mut r = z.clone();
        r.units.retain(|f| f.owner == r.civ);
        for i in [here, stored(&w, dest.0, dest.1)] {
            r.seen[i].as_mut().unwrap().river = true;
        }
        assert_eq!(
            at(&plan(&rules, &r, &u), dest.0, dest.1).unwrap().left,
            left
        );
    }

    // On the client: tips carry the path line and route steps, tooltips off.
    let mut frame = c.frame();
    frame.tips = on_the_map(&c);
    assert!(!frame.tips.is_empty());
    assert!(!frame.route.is_empty());
    let texts = |draws: &[Draw]| -> Vec<String> {
        draws
            .iter()
            .filter_map(|d| match d {
                Draw::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect()
    };
    let real = plan(&rules, &o, &unit);
    let mut checked = 0;
    for t in &frame.tips {
        let lines = texts(&t.draws);
        assert_eq!(lines.len(), 1, "path line only: {lines:?}");
        assert!(lines[0].starts_with("Path: "), "{lines:?}");
        if t.route.is_some() {
            let all = tip_draws(&frame.route, t);
            assert!(all.len() > t.draws.len() || lines[0].contains("this turn"));
            checked += 1;
        }
    }
    assert!(checked > 0);
    let reachable = real.reach.iter().filter(|r| r.is_some()).count();
    assert!(reachable > 1, "the start area is reachable");
    // The unit's own tile has no tip; an unknown tile has none either.
    let (px, py) = (
        c.pan.0 + f64::from(unit.x) * 32. * c.zoom,
        c.pan.1 + f64::from(unit.y) * 16. * c.zoom,
    );
    assert!(tip_at(&frame.tips, px + 20., py).is_none());
    // Viewing mode and dialogs show no route.
    button(&mut c, "Settings");
    assert!(c.frame().route.is_empty());
    key(&mut c, "Escape");
    assert_eq!(c.checkpoint().unwrap(), before, "presentation only");
    assert!(
        c.revision > revision,
        "only the settings toggles changed it"
    );
    assert!(!storage::load_enhancements(&f.saves()).hide_path);
}

#[test]
fn order_names_claim_only_the_measured_bytes() {
    assert_eq!(chrome::order_text(0xff), "NONE");
    assert_eq!(chrome::order_text(1), "Fortifying");
    assert_eq!(chrome::order_text(2), "Fortified");
    // Native goto wake clears orders whose low nibble is 12.
    assert_eq!(chrome::order_text(12), "Go To");
    assert_eq!(chrome::order_text(0x1c), "Go To");
    // Decoded since #561/#560 (evidence §Standing unit orders, §Settlers and
    // Engineers terrain work): sentry and the terrain jobs 4..11.
    for (byte, name) in [
        (3, "Sentry"),
        (4, "Fortress"),
        (5, "Road"),
        (6, "Irrigation"),
        (7, "Mine"),
        (8, "Transform"),
        (9, "Pollution"),
        (10, "Airbase"),
        (11, "Transporter"),
    ] {
        assert_eq!(chrome::order_text(byte), name);
    }
    // Bytes nobody has decoded still show a dash.
    assert_eq!(chrome::order_text(13), "\u{2014}");
}

#[test]
fn moving_units_band_matches_the_reference_branch() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    assert!(c.moving, "{}", c.status);
    let view = c.view().unwrap();
    let o = &view.observation;
    let unit = o
        .units
        .iter()
        .find(|u| c.active.is_some_and(|e| e.slot == u.index))
        .expect("the starting unit is active");
    let rules = &c.loaded.as_ref().unwrap().resources.rules;
    let name = rules.unit_names()[unit.type_id as usize].to_string();
    let terrain = rules.base_terrain_names()[o
        .seen
        .get(paths::stored(o, unit.x, unit.y))
        .copied()
        .flatten()
        .unwrap()
        .terrain as usize]
        .to_string();
    let nation = o.civ_names[o.civ as usize].clone();
    let texts = |c: &Client| -> Vec<String> {
        c.frame()
            .draws
            .into_iter()
            .filter_map(|d| match d {
                Draw::Text { text, .. } => Some(text),
                _ => None,
            })
            .collect()
    };
    // Moving Units: the reference's unit branch, and no Loc line.
    let drawn = texts(&c);
    // The original's stack: Moves, order and nationality beside the icon,
    // then the unit and its terrain under it.
    let left = tips::moves_text(unit.moves_left, 3);
    assert!(drawn.contains(&"Moves".to_string()));
    assert!(drawn.iter().any(|t| t.starts_with(&format!("{left}/"))));
    assert!(
        drawn.contains(&"No orders · no home city".to_string()),
        "{drawn:?}"
    );
    assert!(drawn.contains(&name));
    assert!(drawn.contains(&terrain), "{terrain} in {drawn:?}");
    assert!(drawn.contains(&"Moving Units".to_string()));
    let tips = serde_json::to_string(&c.frame().tips).unwrap();
    assert!(
        tips.contains(&nation),
        "whose realm it is, where the pointer rests"
    );
    // Viewing Pieces keeps the inspected tile.
    key(&mut c, "v");
    assert!(!c.moving);
    let drawn = texts(&c);
    assert!(drawn.contains(&"Viewing Pieces".to_string()));
    assert!(drawn.contains(&terrain));
}

#[test]
fn map_screen_menus_and_band_reach_every_command_and_never_touch_the_game() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    assert!(c.modal.is_none(), "{}", c.status);
    let before = c.checkpoint().unwrap();
    // The two button bars are gone: map-screen buttons are menu titles or
    // live in the top band (#439, decision 0009).
    for b in c.buttons() {
        assert!(
            matches!(b.action, Action::Menu(_) | Action::PediaLink(..))
                || b.x >= c.panels().crowd.0,
            "stray map-screen button {} at ({}, {})",
            b.label,
            b.x,
            b.y
        );
    }
    let labels: Vec<String> = (0..chrome::MENUS.len())
        .flat_map(|m| c.menu_items(m).into_iter().map(|i| i.label))
        .collect();
    for want in [
        "Save Game",
        "Load Game",
        "New Game",
        "Settings",
        "Keys",
        "Quit",
        "Tax Rate",
        "REVOLUTION",
        "Cities",
        "Center View",
        "Zoom In",
        "Zoom Out",
        "Standard Zoom",
        "Build New City",
        "Wait",
        "Skip Turn",
        "Activate Unit",
        "End Player Turn",
        "City Status",
        "Defense Minister",
        "Attitude Advisor",
        "Trade Advisor",
        "Science Advisor",
        "Research",
        "Wonders of the World",
        "Top 5 Cities",
        "Civilization Score",
        "Demographics",
        "Civilization Advances",
        "City Improvements",
        "Military Units",
        "Governments",
        "Terrain Types",
        "Game Concepts",
    ] {
        assert!(labels.iter().any(|l| l == want), "no menu entry {want}");
    }
    assert!(labels.iter().any(|l| l.starts_with("Messages")));
    assert!(labels.iter().any(|l| l.ends_with(" Pieces")));
    // Every menu opens and closes by mouse; a click elsewhere only closes it
    // and never reaches the map underneath.
    let title = |c: &Client, m: usize| {
        c.buttons()
            .into_iter()
            .find(|b| matches!(b.action, Action::Menu(n) if n == m))
            .map(|b| (b.x + 4., b.y + 4.))
            .unwrap()
    };
    let inspect = c.inspect;
    for m in 0..chrome::MENUS.len() {
        let (x, y) = title(&c, m);
        input(&mut c, Input::Click { x, y });
        assert_eq!(c.menu, Some(m));
        assert!(c
            .frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Rect { color, .. } if color == style::menu_drop())));
        assert!(c.frame().tips.is_empty(), "no map tips under an open menu");
        input(&mut c, Input::Click { x: 380., y: 390. });
        assert_eq!(c.menu, None);
        assert!(c.modal.is_none());
    }
    assert_eq!(
        c.inspect, inspect,
        "the closing click did not reach the map"
    );
    // Keyboard: F10 opens Game, arrows move, Escape closes; other keys close
    // the menu and keep their meaning.
    key(&mut c, "F10");
    assert_eq!((c.menu, c.menu_row), (Some(0), Some(0)));
    key(&mut c, "ArrowRight");
    key(&mut c, "ArrowDown");
    assert_eq!((c.menu, c.menu_row), (Some(1), Some(1)));
    key(&mut c, "ArrowLeft");
    key(&mut c, "ArrowLeft");
    assert_eq!(c.menu, Some(chrome::MENUS.len() - 1));
    key(&mut c, "Escape");
    assert_eq!(c.menu, None);
    key(&mut c, "F10");
    key(&mut c, "?");
    assert_eq!(c.menu, None);
    assert!(matches!(c.modal, Some(Modal::Help)));
    key(&mut c, "Escape");
    // Enter runs the highlighted entry: Game > Save game… opens the dialog.
    key(&mut c, "F10");
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Save)), "{}", c.status);
    key(&mut c, "Escape");
    // Menus only open over the map, never over a dialog.
    key(&mut c, "?");
    key(&mut c, "F10");
    assert_eq!(c.menu, None);
    key(&mut c, "Escape");
    // An unavailable entry explains itself and does nothing.
    c.active = None;
    button(&mut c, "Build New City");
    assert_eq!(c.status, "Select an own unit first.");
    assert!(c.modal.is_none());
    // Menu entries run the same actions the keys do.
    button(&mut c, "City Status");
    assert!(
        matches!(c.modal, Some(Modal::Report { .. })),
        "{}",
        c.status
    );
    key(&mut c, "Escape");
    button(&mut c, "Zoom In");
    assert!(c.zoom > 1.);
    button(&mut c, "Standard Zoom");
    assert_eq!(c.zoom, 1.);
    // The top band: status figures, the date and the end-of-turn slot.
    let shows = |c: &Client, s: &str| {
        c.frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Text { text, .. } if text.starts_with(s)))
    };
    // The status opens with population and the original's date (#330).
    assert!(shows(&c, "10,000 People"));
    assert!(shows(&c, "4000 B.C. · 1 city · "));
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::Text { text, .. } if text.contains(" gold · "))));
    assert!(c
        .buttons()
        .iter()
        .any(|b| matches!(b.action, Action::End) && b.x >= c.panels().crowd.0));
    // A click on the small map only scrolls.
    let pan = c.pan;
    let (ox, oy, _) = {
        let (x, y, w, h) = c.small_chart(&c.view().unwrap()).unwrap().place();
        (x + w / 2., y + h / 2., 0.)
    };
    input(&mut c, Input::Click { x: ox, y: oy });
    assert_ne!(c.pan, pan);
    assert!(c.modal.is_none() && c.menu.is_none());
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "menus, the band and the overview never touch the game"
    );
}

/// No two buttons of the current screen overlap (layout B windows).
fn tests_of_city(c: &Client) {
    city_window::assert_places(c, "the city window");
}
fn assert_no_overlaps(c: &Client, screen: &str) {
    let b = c.buttons();
    for (i, p) in b.iter().enumerate() {
        for q in &b[i + 1..] {
            let apart =
                p.x + p.w <= q.x || q.x + q.w <= p.x || p.y + p.h <= q.y || q.y + q.h <= p.y;
            assert!(apart, "{screen}: {} overlaps {}", p.label, q.label);
        }
    }
}

#[test]
fn layout_b_city_and_science_windows_rearrange_without_touching_the_game() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let before = c.checkpoint().unwrap();
    let texts = |c: &Client| -> Vec<(f64, f64, String, String)> {
        c.frame()
            .draws
            .into_iter()
            .filter_map(|d| match d {
                Draw::Text {
                    x, y, text, color, ..
                } => Some((x, y, text, color)),
                _ => None,
            })
            .collect()
    };
    // Decision 0009 / #439: the city window floats over the map in stone
    // panels: title, resources, build, radius, info pane, food and citizens.
    open_city(&mut c);
    assert!(c.city_open);
    assert!(matches!(c.buttons()[0].action, Action::CloseCity));
    assert!(texts(&c)
        .iter()
        .any(|(_, y, t, _)| (88.0..130.0).contains(y) && t == "Athena"));
    assert!(texts(&c)
        .iter()
        .any(|(_, _, t, _)| t == "Population 10,000"));
    // The menu bar stays visible but inert over the city window.
    assert!(texts(&c).iter().any(|(_, y, t, color)| *y < chrome::MENU_H
        && t == "Orders"
        && color == style::menu_disabled()));
    key(&mut c, "F10");
    assert_eq!(c.menu, None);
    for panel in ["Info", "Support", "Improvements", "Happy"] {
        button(&mut c, panel);
        assert_no_overlaps(&c, panel);
        for b in c.buttons() {
            assert!(
                b.x >= 4. && b.x + b.w <= 1020. && b.y >= 30. && b.y + b.h <= 742.,
                "{} leaves the city window",
                b.label
            );
        }
    }
    button(&mut c, "Info");
    assert!(texts(&c).iter().any(|(_, _, t, _)| t == "City Resources"));
    assert!(texts(&c).iter().any(|(_, _, t, _)| t == "Food Storage"));
    assert!(texts(&c).iter().any(|(_, _, t, _)| t == "The city itself"));
    // Four rows of icons, each with its words above it, and none of them on another in either client's face.
    for words in [
        "Food ",
        "Surplus: ",
        "Trade ",
        "Corruption: ",
        "Tax ",
        "Lux ",
        "Sci ",
        "Support: ",
        "Waste: ",
        "Production: ",
    ] {
        let row = |(x, y, t, _): &(f64, f64, String, String)| {
            let (px, py, pw, ph) = city::RESOURCES;
            t.starts_with(words) && (px..px + pw).contains(x) && (py..py + ph).contains(y)
        };
        assert_eq!(texts(&c).iter().filter(|t| row(t)).count(), 1, "{words}");
    }
    tests_of_city(&c);
    key(&mut c, "PageDown");
    assert!(c.city_open);
    key(&mut c, "Escape");
    assert!(!c.city_open);
    // #315: the science advisor window.
    key(&mut c, "F6");
    assert!(matches!(c.modal, Some(Modal::Science)), "{}", c.status);
    assert_no_overlaps(&c, "science");
    let shows = |c: &Client, s: &str| texts(c).iter().any(|(_, _, t, _)| t.starts_with(s));
    assert!(shows(&c, "Researching: "));
    assert!(shows(&c, "Goal: none"));
    assert!(shows(&c, "Available next ("));
    assert!(shows(&c, "Known advances ("));
    assert!(!shows(&c, "Path: "), "estimates are opt-in");
    assert!(!c
        .buttons()
        .iter()
        .any(|b| matches!(b.action, Action::ScienceSort)));
    key(&mut c, "Escape");
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "the rearranged windows are inert"
    );
    // The opt-in estimates: the fifth Settings row.
    button(&mut c, "Settings");
    assert_no_overlaps(&c, "settings");
    button(&mut c, "[ ] Goal estimates in the science advisor");
    assert!(c.enhancements.goal_estimates);
    assert!(storage::load_enhancements(&f.saves()).goal_estimates);
    key(&mut c, "Escape");
    key(&mut c, "F6");
    button(&mut c, "Sort: listed");
    assert!(c.science_by_name);
    assert_no_overlaps(&c, "science with estimates");
    assert_eq!(c.checkpoint().unwrap(), before, "sorting is presentation");
    // A goal shows its path and a labelled estimate.
    button(&mut c, "Set goal…");
    assert!(matches!(c.modal, Some(Modal::Goal)));
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::Science)), "{}", c.status);
    assert!(shows(&c, "Path: "));
    assert!(texts(&c)
        .iter()
        .any(|(_, _, t, _)| t.contains("(estimate)") || t.contains("no estimate")));
}

#[test]
fn city_window_starts_on_a_band_text_boundary() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    open_city(&mut c);
    let draws = c.frame().draws;
    // The map screen stays in view, darkened, and the window lies on it. The band keeps its first lines; stone covers the
    // rest of it on both sides of the window. The cut sits on a text line boundary: a band line must never straddle it, or
    // a prompt would peek out from under a panel (#439).
    let place = |want: &dyn Fn(&Draw) -> bool, what: &str| draws.iter().position(want).expect(what);
    let stone = place(
        &|d| {
            matches!(d, Draw::Tile { x, y, w, h, .. }
                if (*x, *y) == (0., city::CITY_TOP)
                    && *w == f64::from(WIDTH)
                    && *y + *h == c.frame_top())
        },
        "stone covers the band's lower lines",
    );
    let veil = place(
        &|d| {
            matches!(d, Draw::Rect { x, y, w, h, color }
                if (*x, *y, *w, *h) == (0., chrome::MENU_H, f64::from(WIDTH), 768. - chrome::MENU_H)
                    && color == style::veil())
        },
        "the whole map screen is darkened",
    );
    let ground = place(
        &|d| {
            matches!(d, Draw::Rect { x, y, w, h, color }
                if (*x, *y, *w, *h) == city::WINDOW && color == style::inset())
        },
        "the window has a ground of its own",
    );
    assert!(stone < veil && veil < ground);
    for d in &draws[..stone] {
        if let Draw::Text { y, size, .. } = d {
            if (chrome::MENU_H..c.frame_top()).contains(y) {
                assert!(
                    *y + f64::from(*size) <= city::CITY_TOP || *y >= city::CITY_TOP,
                    "band text at {y} straddles the city surface at {}",
                    city::CITY_TOP
                );
            }
        }
    }
    // Hidden band prompts are painted, then covered; city text follows.
    assert!(draws[..stone]
        .iter()
        .any(|d| matches!(d, Draw::Text { y, .. } if y >= &city::CITY_TOP)));
    // The map itself is under the veil, not a black field.
    let (mx, my, mw, mh) = c.map_rect();
    let on_map = |d: &&Draw| {
        matches!(d, Draw::Sprite { x, y, .. }
            if (mx..mx + mw).contains(x) && (my..my + mh).contains(y))
    };
    assert!(draws[..veil].iter().filter(on_map).count() > 10);
    let titled = |d: &Draw| matches!(d, Draw::Text { text, .. } if text == "Athena");
    assert!(
        draws[ground..].iter().any(titled),
        "the city panels paint over the ground"
    );
}

#[test]
fn layout_b_order_strip_and_message_dock_are_opt_in_and_inert() {
    let f = Fixture::new();
    let mut c = f.client();
    unlisted(&mut c);
    start(&mut c);
    founding(&mut c);
    // Off by default: the map keeps its full height, no strip, no dock.
    assert_eq!(c.map_rect(), chrome::MAP);
    let has_button = |c: &Client, s: &str| c.buttons().iter().any(|b| b.label.starts_with(s));
    assert!(!has_button(&c, "Wait [W]"));
    assert!(!has_button(&c, "All messages"));
    // Play two turns so the log has messages.
    for _ in 0..2 {
        key(&mut c, "Ctrl+n");
        if matches!(c.modal, Some(Modal::Confirm { .. })) {
            key(&mut c, "Enter");
        }
        while c.advancing {
            input(&mut c, Input::Tick);
        }
        research(&mut c);
        if c.modal.is_some() {
            key(&mut c, "Escape");
        }
    }
    let before = c.checkpoint().unwrap();
    button(&mut c, "Settings");
    assert_no_overlaps(&c, "settings with seven rows");
    button(&mut c, "[ ] Order buttons under the map");
    button(&mut c, "[ ] Message log panel");
    key(&mut c, "Escape");
    let saved = storage::load_enhancements(&f.saves());
    assert!(saved.order_strip && saved.message_dock);
    // #312: the map is shorter by the strip; the strip's buttons sit under it.
    let (mx, my, mw, mh) = c.map_rect();
    assert_eq!(mh, chrome::MAP.3 - chrome::STRIP_H);
    for label in [
        "Move [V]",
        "Wait [W]",
        "Skip [Space]",
        "Found city [B]",
        "Activate [A]",
    ] {
        let b = c
            .buttons()
            .into_iter()
            .find(|b| b.label == label || (label == "Move [V]" && b.label == "View [V]"))
            .unwrap_or_else(|| panic!("no strip button {label}"));
        assert!(
            b.y >= my + mh && b.x >= mx && b.x + b.w <= mx + mw,
            "{label}"
        );
    }
    assert!(!c.on_map(400., my + mh + 10.), "the strip is not map");
    // A strip button sends what its key sends: Wait cycles the active unit.
    let active = c.active;
    button(&mut c, "Wait [W]");
    assert!(c.active.is_some() || active.is_none());
    // #313: the dock lists the latest messages, newest first.
    let texts: Vec<String> = c
        .frame()
        .draws
        .into_iter()
        .filter_map(|d| match d {
            Draw::Text { x, text, .. } if x >= 768. => Some(text),
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|t| t == "Messages"));
    let newest = c.notice_log.last().map(|(t, _)| format!("T{t} "));
    if let Some(prefix) = newest {
        assert!(texts.iter().any(|t| t.starts_with(&prefix)), "{texts:?}");
    }
    assert_no_overlaps(&c, "map with strip and dock");
    button(&mut c, "All messages");
    assert!(matches!(c.modal, Some(Modal::Messages)));
    key(&mut c, "Escape");
    // Still no overlaps with a stack inspected and the dock squeezed.
    let city = c.view().unwrap().observation.cities[0].clone();
    c.inspect = Some((city.x, city.y));
    assert_no_overlaps(&c, "map with a stack, strip and dock");
    // A minimap click still only scrolls in the dock layout.
    let pan = c.pan;
    input(&mut c, Input::Click { x: 1000., y: 100. });
    assert_ne!(c.pan, pan);
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "the strip's Wait, the dock and the settings never touch the game"
    );
}

#[test]
fn wide_stage_widens_the_map_centres_windows_and_toggles_full_screen() {
    use super::{stage_width, MAX_WIDTH};
    assert_eq!(stage_width(1024, 768), WIDTH);
    assert_eq!(stage_width(1920, 1080), 1365);
    assert_eq!(stage_width(2560, 1080), MAX_WIDTH);
    assert_eq!(stage_width(800, 600), WIDTH);
    assert_eq!(stage_width(1000, 0), WIDTH);
    let f = Fixture::new();
    let mut c = f.client();
    unlisted(&mut c);
    // Setup is centred too.
    let display = |c: &mut Client, width: u32, fullscreen: bool| {
        let id = c.receipts.len() as u64 + 1;
        // Accepted at any revision: a window can resize at any time.
        c.input(
            c.revision.saturating_sub(3),
            id,
            Input::Display {
                width,
                fullscreen,
                tall: 768.,
            },
        )
        .unwrap();
    };
    display(&mut c, 1365, false);
    button(&mut c, "Options");
    let quick = c
        .buttons()
        .into_iter()
        .find(|b| matches!(b.action, Action::QuickStart))
        .unwrap();
    assert_eq!(quick.x, 100. + 170.);
    start(&mut c);
    founding(&mut c);
    let before = c.checkpoint().unwrap();
    assert_eq!(c.frame().width, 1365.);
    display(&mut c, 4000, false);
    assert_eq!(c.frame().width, f64::from(MAX_WIDTH));
    display(&mut c, 500, false);
    assert_eq!(c.frame().width, f64::from(WIDTH));
    display(&mut c, 1365, false);
    // The map takes the extra width less the side column (#337); the side
    // column stays at the right edge below the band.
    let (mx, _, mw, _) = c.map_rect();
    assert_eq!(
        (mx, mw),
        (20., 1365. - 232. - 8. - 8. - 20. - crate::client::bars::BAR)
    );
    assert!(c.on_map(860., 300.));
    assert!(!c.on_map(1130., 300.), "the side column is not map");
    assert_eq!(c.side_x(), Some(1365. - 232. - 8.));
    for b in c.buttons() {
        if !matches!(b.action, Action::Menu(_)) && b.y >= chrome::MENU_H + chrome::BAND_H {
            assert!(
                b.x >= c.side_x().unwrap(),
                "{} left of the columns",
                b.label
            );
        }
    }
    assert!(c.frame().draws.iter().any(
        |d| matches!(d, Draw::Rect { w, color, .. } if *w == 1365. && color == style::menu_bar())
    ));
    // Centring keeps a unit in the middle of the wider map.
    c.action(Action::Center).unwrap();
    if c.active.is_none() {
        let city = c.view().unwrap().observation.cities[0].clone();
        let px = c.pan.0 + f64::from(city.x) * 32. * c.zoom;
        // On a whole pixel.
        assert!((px - 20. - c.map_rect().2 / 2.).abs() <= 0.5);
    }
    // Dialogs keep their layout, centred: Help's Close sits 170 px right.
    key(&mut c, "?");
    let close = c
        .buttons()
        .into_iter()
        .find(|b| matches!(b.action, Action::Accept))
        .unwrap();
    assert_eq!(close.x, 212. + 170.);
    input(
        &mut c,
        Input::Click {
            x: close.x + 3.,
            y: close.y + 3.,
        },
    );
    assert!(c.modal.is_none());
    key(&mut c, "Ctrl+s");
    assert_eq!(c.frame().entry.unwrap().x, 212. + 170.);
    key(&mut c, "Escape");
    // The city window too: wider than on a narrow stage, and in the middle of this one.
    open_city(&mut c);
    let (x, _, w, _) = c.city_window();
    let (left, right) = (x + c.dx(), x + c.dx() + w);
    assert!(left >= 0. && right <= 1365. && (left - (1365. - right)).abs() <= 1.);
    for b in c.buttons() {
        assert!(
            matches!(b.action, Action::Menu(_)) || b.x >= left && b.x + b.w <= right,
            "{} outside the centred city window",
            b.label
        );
    }
    key(&mut c, "Escape");
    // Full screen: Alt+Enter or View > Full screen asks; the adapter reports.
    key(&mut c, "Alt+Enter");
    assert!(c.frame().fullscreen);
    assert!(c.menu_items(2).iter().any(|i| i.label == "Window"));
    button(&mut c, "Window");
    assert!(!c.frame().fullscreen);
    button(&mut c, "Full Screen");
    assert!(c.frame().fullscreen);
    display(&mut c, 1365, false);
    assert!(!c.frame().fullscreen, "the adapter's report wins");
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "display changes are presentation"
    );
}

/// Multi-map scenarios (Midgard, ToTPP Warring States; #331) start on their
/// first map and draw it.
#[test]
fn multi_map_scenario_starts_on_its_first_map() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    for (path, title) in [
        // Narrow stages shorten the title, so match its start.
        ("Midgard/Midgard.SCN", "Midgard · "),
        // Its scripts take all maps, and there the title names the one in sight.
        ("Scenario/china/Warring States.scn", "Map 1 · "),
    ] {
        if !Path::new(&home).join(path).is_file() {
            eprintln!("skipping {path}: not installed");
            continue;
        }
        let scratch = tempfile::tempdir().unwrap();
        let mut c = seeded_client(home.clone(), scratch.path().join("saves"));
        button(&mut c, "Open scenario (experimental)");
        c.pick_scenario(path).unwrap();
        button(&mut c, "Play alone");
        assert!(c.loaded.is_some(), "{path}: {}", c.status);
        let frame = c.frame();
        assert!(
            frame
                .draws
                .iter()
                .any(|d| matches!(d, Draw::Text { text, .. } if text.contains(title))),
            "{path}: title names the scenario, or the map in sight"
        );
    }
}

/// The barbarians' ransom (#876) in the original's words: Fall of Rome as the West Romans, the first
/// End Turn. The lab saw the same two demands in the running original: the same cities, the same
/// tribes and, by the luck of this seed, the same amounts. Self-skips without CIVTOT_HOME or FallRome.
#[test]
fn the_barbarians_ask_a_ransom_for_eburacum_and_lindum() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    if !Path::new(&home).join("FallRome/ROMFALL.scn").is_file() {
        eprintln!("skipping: no FallRome scenario");
        return;
    }
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    c.pick_scenario("FallRome/ROMFALL.scn").unwrap();
    button(&mut c, "Play alone");
    let ask = |c: &mut Client, city: &str, tribe: &str, wanted: i32| {
        for _ in 0..4000 {
            if c.modal.is_some() || !c.advancing {
                break;
            }
            input(c, Input::Tick);
        }
        let Some(Modal::Ransom { .. }) = &c.modal else {
            panic!("no ransom for {city}: {}", texts_of(c).join("|"));
        };
        let v = c.view().unwrap();
        let Some(Decision::Ransom { gold, .. }) = v.decision else {
            panic!("no decision");
        };
        assert_eq!(gold, wanted);
        let shown = texts_of(c).join(" ");
        let shown = shown.split_whitespace().collect::<Vec<_>>().join(" ");
        for words in [
            "Defense Minister".to_string(),
            format!("The leader of the Barbarian {tribe} has sent us"),
            format!("of {city} unless you pay us {gold} gold at once!"),
        ] {
            assert!(shown.contains(&words), "{words}\n{shown}");
        }
        gold
    };
    // The client starts a scenario with a seed of its own drawing: the same start with a fixed one.
    let loaded = c.loaded.as_mut().unwrap();
    let files =
        crate::resources::Resources::load_scenario(Path::new(&c.home), "FallRome/ROMFALL.scn")
            .unwrap()
            .1;
    loaded.session = HumanSession::scenario_initialized_current(
        engine::human::ScenarioInput {
            path: &files.path,
            snapshot: &files.bytes,
            rules: loaded.resources.rules.clone(),
            events: files.events.first.map(engine::events::EventEngine::new),
        },
        1,
        engine::campaign::AiPolicy::BuiltIn1,
        6,
        &loaded.identity,
    )
    .unwrap();
    c.refresh();
    // Whatever the start shows first is closed.
    while c.modal.is_some() {
        key(&mut c, "Enter");
    }
    key(&mut c, "Ctrl+n");
    button(&mut c, "Accept"); // with units that could still move
    ask(&mut c, "Eburacum", "Jutes", 9900);
    // Its checkpoint opens with the question.
    assert!(c.checkpoint().unwrap().contains("wake-barbarians"));
    button(&mut c, "\"Do your worst!\"");
    let gold = ask(&mut c, "Lindum", "Bulgars", 9600);
    let before = c.view().unwrap().observation.treasury;
    button(&mut c, &format!("Pay {gold} gold."));
    let v = c.view().unwrap();
    assert_eq!(v.observation.treasury, before - gold);
    assert_eq!(v.phase, Phase::Opponents);
    assert!(c.modal.is_none() && c.advancing);
}

/// Experimental scenario entry (decision 0008, 2026-11-18): the setup screen
/// lists the installation's scenarios, shows the preflight with its gaps,
/// starts only on Accept, and engine checkpoints of the scenario reload from
/// a fresh client. Self-skips without CIVTOT_HOME or FallRome.
#[test]
fn experimental_scenario_entry_lists_preflights_starts_and_reloads() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        eprintln!("skipping: CIVTOT_HOME unset");
        return;
    };
    if !Path::new(&home).join("FallRome/ROMFALL.scn").is_file() {
        eprintln!("skipping: no FallRome scenario");
        return;
    }
    let scratch = tempfile::tempdir().unwrap();
    let saves = scratch.path().join("saves");
    let mut c = seeded_client(home.clone(), saves.clone());
    button(&mut c, "Open scenario (experimental)");
    assert!(matches!(c.modal, Some(Modal::Scenarios)), "{}", c.status);
    assert!(c.scenarios.iter().any(|p| p == "FallRome/ROMFALL.scn"));
    // Multi-map files, on their first map alone, say so (#331); `tests::maps` opens Midgard on all. One with
    // Lua scripts, which reach over all maps, is played on all of them.
    for (path, first) in [
        ("Midgard/Midgard.SCN", "Only the first of 4 maps"),
        ("Scenario/china/Warring States.scn", "Played on all 2 maps"),
    ] {
        if !c.scenarios.iter().any(|p| p == path) {
            continue;
        }
        c.pick_scenario_on(path, Some(false)).unwrap();
        let Some(Modal::ScenarioStart(choice)) = &c.modal else {
            panic!("no {path} preflight: {}", c.status);
        };
        assert!(
            choice.preflight.gaps[0].starts_with(first),
            "{:?}",
            choice.preflight.gaps
        );
        key(&mut c, "Escape");
    }
    while !c
        .buttons()
        .iter()
        .any(|b| b.label == "FallRome/ROMFALL.scn")
    {
        key(&mut c, "PageDown");
    }
    button(&mut c, "FallRome/ROMFALL.scn");
    let Some(Modal::ScenarioStart(choice)) = &c.modal else {
        panic!("no preflight: {}", c.status);
    };
    assert!(c.loaded.is_none(), "the preflight starts nothing");
    assert!(choice
        .preflight
        .gaps
        .iter()
        .any(|g| g.contains("fresh engine turn")));
    // The span the original's own briefing prints (#875).
    assert_eq!(choice.date.as_deref(), Some("Dec 429 to Mar 476"));
    let civs = choice.preflight.civs.len();
    assert!(civs >= 2);
    // A save of that game resumes the West Romans' turn (#874).
    let save = "Scenario/FallRome/429dec.sav";
    if c.scenarios.iter().any(|p| p == save) {
        c.pick_scenario(save).unwrap();
        let Some(Modal::ScenarioStart(choice)) = &c.modal else {
            panic!("no preflight of the save: {}", c.status);
        };
        let gaps = &choice.preflight.gaps;
        assert!(gaps.iter().any(|g| g.contains("Resumes the saved turn")));
        assert!(gaps.iter().any(|g| g.contains("saved map knowledge")));
        c.pick_scenario("FallRome/ROMFALL.scn").unwrap();
    }
    // Esc goes back to the list; picking again shows the same preflight.
    key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::Scenarios)));
    c.pick_scenario("FallRome/ROMFALL.scn").unwrap();
    button(&mut c, "Play alone");
    assert!(
        c.modal
            .as_ref()
            .is_none_or(|m| !matches!(m, Modal::ScenarioStart(_))),
        "{}",
        c.status
    );
    let frame = c.frame();
    assert!(
        frame.draws.iter().any(
            |d| matches!(d, Draw::Text { text, .. } if text.contains("West Romans: Dec 429, turn 0"))
        ),
        "the title says whose game it is, and when"
    );
    let saved = c.checkpoint().unwrap();
    assert!(saved.starts_with("totengine-human 3\n"));
    assert!(saved.contains("\nsetup scenario "));
    // An event of the first turn may have a text to show; its box is closed first.
    while matches!(c.modal, Some(Modal::Notice { .. })) {
        key(&mut c, "Enter");
    }
    key(&mut c, "Ctrl+s");
    edit(&mut c, "rome");
    key(&mut c, "Enter");
    // A fresh client (setup screen, nothing loaded) reloads it.
    let mut d = seeded_client(home, saves);
    key(&mut d, "Ctrl+l");
    edit(&mut d, "rome");
    key(&mut d, "Enter");
    assert_eq!(d.checkpoint().unwrap(), saved, "{}", d.status);
    assert!(
        d.status == "Loaded: rome (Fall of the Roman Empire)",
        "{}",
        d.status
    );
}

#[test]
fn installed_saved_knowledge_gap_is_visible_before_starting() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    c.pick_scenario("Original/Ph_Auto2.SAV").unwrap();
    assert!(c.loaded.is_none());
    button(&mut c, "What is different here");
    // All of them can be read, page after page.
    let mut text = String::new();
    while let Some(Modal::ScenarioStart(choice)) = &c.modal {
        if choice.page == brief::Page::Front {
            break;
        }
        for d in c.frame().draws {
            if let Draw::Text { text: words, .. } = d {
                text += &format!("{} ", words.trim());
            }
        }
        key(&mut c, "Enter");
    }
    assert!(
        text.contains("begins with the map as they knew it"),
        "{text}"
    );
    assert!(
        text.contains("ToTEngine's own last screen"),
        "the new disclosure must not hide the ending policy: {text}"
    );
    key(&mut c, "Escape");
    assert!(c.loaded.is_none());
}

#[test]
fn installed_saved_view_uses_schema_two_and_failed_restore_is_atomic() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let f = Fixture::new();
    let mut c = Client::new(home, f.0.join("saved-view-saves"));
    c.pick_scenario("Original/Ph_Auto2.SAV").unwrap();
    let Some(Modal::ScenarioStart(choice)) = c.modal.clone() else {
        panic!("preflight");
    };
    c.start_scenario(&choice).unwrap();
    c.modal = None;
    ready(&mut c);
    let view = c.view().unwrap();
    assert_eq!(
        view.observation.seen.iter().filter(|t| t.is_some()).count(),
        59
    );
    assert_eq!(
        view.observation
            .units
            .iter()
            .map(|u| u.index)
            .collect::<Vec<_>>(),
        [6, 9, 18, 26]
    );
    assert!(matches!(
        view.decision,
        Some(engine::human::Decision::Research { .. })
    ));
    let checkpoint = c.checkpoint().unwrap();
    assert!(checkpoint.contains("initializer 2 profile experimental-saved-view-v1 "));
    let origin = HumanSession::checkpoint_scenario(&checkpoint).unwrap();
    let assets = c.assets.clone();
    let active = c.active;
    let bad = checkpoint.replacen("initializer 2 ", "initializer 99 ", 1);
    assert!(c.restore_scenario(&origin, &bad).is_err());
    assert_eq!(c.checkpoint().unwrap(), checkpoint);
    assert_eq!(c.assets, assets);
    assert_eq!(c.active, active);
    c.restore_scenario(&origin, &checkpoint).unwrap();
    assert_eq!(c.checkpoint().unwrap(), checkpoint);
    assert_eq!(
        c.view()
            .unwrap()
            .observation
            .seen
            .iter()
            .filter(|t| t.is_some())
            .count(),
        59
    );
}

#[test]
fn installed_checked_checkpoint_uses_saved_viewport_and_next_turn_anchor() {
    use crate::resources::original::OriginalCapture;

    let Some(installation) = std::env::var_os("CIVTOT_HOME") else {
        return;
    };
    let installation = Path::new(&installation);
    let home = tempfile::tempdir().unwrap();
    fs::create_dir(home.path().join("Original")).unwrap();
    let path = "Original/Ph_Auto2.SAV";
    let installed = OriginalCapture::capture(installation, path).unwrap();
    for source in installed.resources().sources.values() {
        fs::copy(
            installation.join(&source.relative),
            home.path().join(&source.relative),
        )
        .unwrap();
    }
    for (name, role) in [("Labels.txt", "labels"), ("Describe.txt", "describe")] {
        fs::write(
            home.path().join("Original").join(name),
            installed.captured_bytes(role).unwrap(),
        )
        .unwrap();
    }
    let reference = OriginalCapture::capture(home.path(), path).unwrap();
    let files = reference.files();
    let checkpoint = reference.prepare_replay_checkpoint().unwrap();
    let saves = home.path().join("saves");
    storage::save_scenario(&saves, "checked-turn", &checkpoint, &files.bytes).unwrap();
    fs::remove_file(home.path().join(path)).unwrap();
    let mut c = Client::new(home.path().to_str().unwrap().to_owned(), saves);
    key(&mut c, "Ctrl+l");
    edit(&mut c, "checked-turn");
    key(&mut c, "Enter");
    assert_eq!(
        c.checkpoint().as_deref(),
        Some(checkpoint.as_str()),
        "{}",
        c.status
    );
    assert_eq!(c.active.map(|actor| actor.slot), Some(9));
    assert_eq!(c.inspect, Some((61, 5)));
    assert!(c.moving);

    for next in [6, 26, 18, 26] {
        key(&mut c, "w");
        assert_eq!(c.active.map(|actor| actor.slot), Some(next));
        assert!(c
            .view()
            .unwrap()
            .observation
            .units
            .iter()
            .all(|unit| unit.moves_left == 3));
        assert_eq!(
            c.view().unwrap().observation.seen.iter().flatten().count(),
            59
        );
    }
    key(&mut c, "Ctrl+s");
    edit(&mut c, "waiting");
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "waiting");
    key(&mut c, "Enter");
    assert_eq!(c.active.map(|actor| actor.slot), Some(26));
    assert_eq!(c.status, "Loaded: waiting (Ph_Auto2)");

    key(&mut c, "Ctrl+l");
    edit(&mut c, "checked-turn");
    key(&mut c, "Enter");
    key(&mut c, "w");
    key(&mut c, "7");
    assert_eq!(c.active.map(|actor| actor.slot), Some(26));
    assert_eq!(
        c.view().unwrap().observation.seen.iter().flatten().count(),
        60
    );
    key(&mut c, "Ctrl+s");
    edit(&mut c, "moved-after-wait");
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "moved-after-wait");
    key(&mut c, "Enter");
    assert_eq!(c.active.map(|actor| actor.slot), Some(26));

    key(&mut c, "Ctrl+l");
    edit(&mut c, "checked-turn");
    key(&mut c, "Enter");
    key(&mut c, "w");
    for slot in [6, 26, 18, 9] {
        assert_eq!(c.active.map(|actor| actor.slot), Some(slot));
        key(&mut c, " ");
    }
    assert_eq!(c.inspect, Some((61, 5)));

    key(&mut c, "Ctrl+l");
    edit(&mut c, "checked-turn");
    key(&mut c, "Enter");
    for slot in [9, 6, 26, 18] {
        assert_eq!(c.active.map(|actor| actor.slot), Some(slot));
        key(&mut c, " ");
        assert_eq!(c.status, "skipped");
    }
    assert_eq!(c.inspect, Some((51, 9)));
    c.order(Command::EndTurn).unwrap();
    for _ in 0..32 {
        if c.view().unwrap().phase == Phase::Human {
            break;
        }
        input(&mut c, Input::Tick);
    }
    assert_eq!(c.view().unwrap().observation.turn, 44);
    assert_eq!(c.active.map(|actor| actor.slot), Some(18));
    assert_eq!(c.inspect, Some((51, 9)));
    assert!(c.moving);

    key(&mut c, "Ctrl+l");
    edit(&mut c, "checked-turn");
    key(&mut c, "Enter");
    let initial = c.view().unwrap();
    let city = *initial.cities.iter().find(|city| city.slot == 5).unwrap();
    c.order(Command::Worker { city, tile: 4 }).unwrap();
    let quote = c
        .view()
        .unwrap()
        .city_production
        .iter()
        .find(|production| production.index == city.slot)
        .unwrap()
        .hurry
        .unwrap();
    c.order(Command::Buy { city, quote }).unwrap();
    let anchor = *initial.units.iter().find(|actor| actor.slot == 18).unwrap();
    c.action(Action::Unit(anchor)).unwrap();
    assert_eq!(c.inspect, Some((51, 9)));
    c.order(Command::EndTurn).unwrap();
    for _ in 0..32 {
        if c.view().unwrap().phase == Phase::Human {
            break;
        }
        input(&mut c, Input::Tick);
    }
    let after = c.view().unwrap();
    assert_eq!(after.observation.turn, 44);
    assert_eq!(after.observation.seen, initial.observation.seen);
    assert_eq!(c.active, Some(anchor));
    assert!(c.moving);

    // Replay the end-turn-only route from the private checkpoint. Use the
    // captured inspection anchor as the input to the turn-51 selector.
    key(&mut c, "Ctrl+l");
    edit(&mut c, "checked-turn");
    key(&mut c, "Enter");
    for turn in 43..51 {
        let view = c.view().unwrap();
        assert_eq!((view.phase, view.observation.turn), (Phase::Human, turn));
        if view.decision.is_some() {
            assert_eq!(turn, 48);
            research(&mut c);
        }
        assert!(c.view().unwrap().decision.is_none());
        if turn == 50 {
            c.inspect = Some((61, 5));
        }
        c.order(Command::EndTurn).unwrap();
        for _ in 0..64 {
            if c.view().unwrap().phase == Phase::Human {
                break;
            }
            input(&mut c, Input::Tick);
        }
    }
    let turn51 = c.view().unwrap();
    assert_eq!((turn51.phase, turn51.observation.turn), (Phase::Human, 51));
    assert!(turn51.decision.is_none());
    assert_eq!(turn51.observation.seen.iter().flatten().count(), 59);
    assert_eq!(c.active.map(|actor| actor.slot), Some(9));
    let before_wait = c.checkpoint().unwrap();
    key(&mut c, "w");
    assert_eq!(c.status, "waited");
    assert_eq!(c.active.map(|actor| actor.slot), Some(6));
    let mut expected = turn51.observation;
    expected.last_result = Some(engine::player::OrderResult::Waited);
    assert_eq!(c.view().unwrap().observation, expected);
    let waiting = c.checkpoint().unwrap();
    assert_ne!(waiting, before_wait);
    key(&mut c, "Ctrl+s");
    edit(&mut c, "turn-51-wait");
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "turn-51-wait");
    key(&mut c, "Enter");
    assert_eq!(c.checkpoint().as_deref(), Some(waiting.as_str()));
    assert_eq!(c.active.map(|actor| actor.slot), Some(6));
    for slot in [26, 36, 18, 26] {
        let previous = c.checkpoint().unwrap();
        key(&mut c, "w");
        assert_eq!(c.status, "waited");
        assert_eq!(c.active.map(|actor| actor.slot), Some(slot));
        assert_ne!(c.checkpoint().unwrap(), previous);
        assert_eq!(c.view().unwrap().observation, expected);
    }
    let reset = c.checkpoint().unwrap();
    key(&mut c, "Ctrl+s");
    edit(&mut c, "turn-51-wait-cycle");
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "turn-51-wait-cycle");
    key(&mut c, "Enter");
    assert_eq!(c.checkpoint().as_deref(), Some(reset.as_str()));
    assert_eq!(c.active.map(|actor| actor.slot), Some(26));

    key(&mut c, "Ctrl+l");
    edit(&mut c, "turn-51-wait");
    key(&mut c, "Enter");
    assert_eq!(c.active.map(|actor| actor.slot), Some(6));
    key(&mut c, " ");
    assert_eq!(c.status, "skipped");
    assert_eq!(c.active.map(|actor| actor.slot), Some(26));
    let mut skipped = expected;
    skipped.last_result = Some(engine::player::OrderResult::Skipped);
    skipped
        .units
        .iter_mut()
        .find(|unit| unit.index == 6)
        .unwrap()
        .moves_left = 0;
    assert_eq!(c.view().unwrap().observation, skipped);
    let checkpoint_after_skip = c.checkpoint().unwrap();
    key(&mut c, "Ctrl+s");
    edit(&mut c, "turn-51-skip");
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "turn-51-skip");
    key(&mut c, "Enter");
    assert_eq!(
        c.checkpoint().as_deref(),
        Some(checkpoint_after_skip.as_str())
    );
    assert_eq!(c.active.map(|actor| actor.slot), Some(26));

    key(&mut c, "7");
    assert_eq!(c.status, "moved");
    assert_eq!(c.active.map(|actor| actor.slot), Some(18));
    let departure = c.view().unwrap();
    assert_eq!(departure.observation.seen.iter().flatten().count(), 59);
    let mover = departure
        .observation
        .units
        .iter()
        .find(|unit| unit.index == 26)
        .unwrap();
    assert_eq!((mover.x, mover.y, mover.moves_left), (52, 8, 0));
    let checkpoint_after_move = c.checkpoint().unwrap();
    key(&mut c, "Ctrl+s");
    edit(&mut c, "turn-51-departure");
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "turn-51-departure");
    key(&mut c, "Enter");
    assert_eq!(
        c.checkpoint().as_deref(),
        Some(checkpoint_after_move.as_str())
    );
    assert_eq!(c.active.map(|actor| actor.slot), Some(18));

    key(&mut c, "7");
    assert_eq!(c.status, "moved");
    assert_eq!(c.active.map(|actor| actor.slot), Some(36));
    let followon = c.view().unwrap();
    assert_eq!(followon.observation.seen.iter().flatten().count(), 60);
    let mover = followon
        .observation
        .units
        .iter()
        .find(|unit| unit.index == 18)
        .unwrap();
    assert_eq!((mover.x, mover.y, mover.moves_left), (50, 8, 0));
    let followon_checkpoint = c.checkpoint().unwrap();
    key(&mut c, "Ctrl+s");
    edit(&mut c, "turn-51-followon");
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "turn-51-followon");
    key(&mut c, "Enter");
    assert_eq!(
        c.checkpoint().as_deref(),
        Some(followon_checkpoint.as_str())
    );
    assert_eq!(c.active.map(|actor| actor.slot), Some(36));

    key(&mut c, "7");
    assert_eq!(c.status, "moved");
    assert_eq!(c.active.map(|actor| actor.slot), Some(9));
    let arrival = c.view().unwrap();
    assert_eq!(arrival.observation.seen, followon.observation.seen);
    for slot in [26, 36] {
        let unit = arrival
            .observation
            .units
            .iter()
            .find(|unit| unit.index == slot)
            .unwrap();
        assert_eq!((unit.x, unit.y, unit.moves_left), (52, 8, 0));
    }
    let arrival_checkpoint = c.checkpoint().unwrap();
    key(&mut c, "Ctrl+s");
    edit(&mut c, "turn-51-field-stack");
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "turn-51-field-stack");
    key(&mut c, "Enter");
    assert_eq!(c.checkpoint().as_deref(), Some(arrival_checkpoint.as_str()));
    assert_eq!(c.active.map(|actor| actor.slot), Some(9));

    let before = c.checkpoint().unwrap();
    let assets = c.assets.clone();
    let active = c.active;
    let pan = c.pan;
    fs::write(home.path().join("Original/Rules.txt"), b"changed").unwrap();
    let origin = HumanSession::checkpoint_scenario(&checkpoint).unwrap();
    assert!(c.restore_scenario(&origin, &checkpoint).is_err());
    assert_eq!(c.checkpoint().as_deref(), Some(before.as_str()));
    assert_eq!(c.assets, assets);
    assert_eq!(c.active, active);
    assert_eq!(c.pan, pan);
}

#[test]
fn scenario_picker_suspends_opponents_until_cancel() {
    let f = Fixture::new();
    let path = "Original/Test.sav";
    let original = engine::tests_support::synthetic_save_bytes();
    fs::write(f.0.join(path), &original).unwrap();
    let mut c = f.client();
    start(&mut c);
    research(&mut c);
    key(&mut c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(&mut c, "Enter");
    }
    assert_eq!(c.view().unwrap().phase, Phase::Opponents);
    assert!(c.frame().advancing);
    button(&mut c, "Pause opponents");
    for was_running in [false, true] {
        if was_running {
            button(&mut c, "Continue opponents");
        }
        assert_eq!(c.frame().advancing, was_running);
        let checkpoint = c.checkpoint().unwrap();
        button(&mut c, "Open Scenario");
        assert!(matches!(c.modal, Some(Modal::Scenarios)));
        assert!(!c.frame().advancing);
        input(&mut c, Input::Tick);
        assert_eq!(c.checkpoint().unwrap(), checkpoint);
        button(&mut c, path);
        assert!(matches!(c.modal, Some(Modal::ScenarioStart(_))));
        assert!(!c.frame().advancing);
        input(&mut c, Input::Tick);
        assert_eq!(c.checkpoint().unwrap(), checkpoint);
        let mut changed = original.clone();
        changed[668] ^= 1;
        fs::write(f.0.join(path), changed).unwrap();
        key(&mut c, "Enter");
        assert!(c.status.contains("changed"), "{}", c.status);
        assert!(matches!(c.modal, Some(Modal::ScenarioStart(_))));
        assert!(!c.frame().advancing);
        assert_eq!(c.checkpoint().unwrap(), checkpoint);
        fs::write(f.0.join(path), &original).unwrap();
        key(&mut c, "Escape");
        assert!(matches!(c.modal, Some(Modal::Scenarios)));
        assert!(!c.frame().advancing);
        key(&mut c, "Escape");
        assert!(c.modal.is_none());
        assert_eq!(c.frame().advancing, was_running);
        assert_eq!(c.checkpoint().unwrap(), checkpoint);
        input(&mut c, Input::Tick);
        assert_eq!(c.checkpoint().unwrap() != checkpoint, was_running);
    }
}

#[test]
fn original_save_inspection_keeps_an_active_session_and_its_scheduling() {
    let f = Fixture::new();
    let path = "Original/Test.sav";
    fs::write(f.0.join(path), b"invalid save").unwrap();
    let mut c = f.client();
    start(&mut c);
    research(&mut c);
    key(&mut c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(&mut c, "Enter");
    }
    assert_eq!(c.view().unwrap().phase, Phase::Opponents);
    assert!(c.frame().advancing);
    let checkpoint = c.checkpoint().unwrap();
    let assets = c.assets.clone();
    button(&mut c, "Inspect ToT Save or Scenario");
    assert!(matches!(c.modal, Some(Modal::OriginalSaves)));
    let list_modal = c.modal_id;
    button(&mut c, path);
    let Some(Modal::OriginalSaveReport { lines, .. }) = &c.modal else {
        panic!("expected inspection report");
    };
    assert!(
        lines[0].contains("required dependency missing"),
        "{lines:?}"
    );
    assert_ne!(c.modal_id, list_modal);
    assert!(!c.frame().advancing);
    input(&mut c, Input::Tick);
    key(&mut c, "Enter");
    assert!(matches!(c.modal, Some(Modal::OriginalSaves)));
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    assert!(c.frame().advancing);
    assert_eq!(c.assets, assets);
    assert_eq!(c.checkpoint().unwrap(), checkpoint);
}

#[test]
fn installed_original_inspection_reports_the_saved_human_view() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let scratch = tempfile::tempdir().unwrap();
    let mut c = seeded_client(home, scratch.path().join("saves"));
    button(&mut c, "Inspect ToT save / scenario");
    let source = "Original/Ph_Auto2.SAV";
    let index = c.scenarios.iter().position(|p| p == source).unwrap();
    for _ in 0..index / scenario::SCENARIO_ROWS {
        key(&mut c, "PageDown");
    }
    button(&mut c, source);
    let Some(Modal::OriginalSaveReport { lines, .. }) = &c.modal else {
        panic!("expected inspection report");
    };
    assert!(
        lines.iter().any(|l| l.contains("59 explored tiles")),
        "{lines:?}"
    );
    assert!(lines.iter().any(|l| l.contains("retained native resume")));
    assert!(lines.iter().any(|l| l.contains("no pending choice")));
    assert!(lines
        .iter()
        .any(|l| l.contains("initialize a clean event state")));
    assert!(lines
        .iter()
        .any(|l| l.contains("still requires verified saved-round continuation")));
    assert!(c.checkpoint().is_none());
    assert!(!scratch.path().join("saves").exists());
    // Paging inside the report leaves the list's page for Back (#372).
    key(&mut c, "PageDown");
    key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::OriginalSaves)));
    assert_eq!(c.page, index / scenario::SCENARIO_ROWS);
    assert!(c.buttons().iter().any(|b| b.label == source));
}

#[test]
fn scenario_confirmation_requires_the_inputs_shown_at_preflight() {
    let f = Fixture::new();
    let path = "Original/Test.sav";
    let save = engine::tests_support::synthetic_save_bytes();
    fs::write(f.0.join(path), &save).unwrap();
    let labels = f.0.join("Labels.txt");
    fs::write(&labels, "@LABELS\n2\nB.C.\nA.D.\n").unwrap();
    let mut c = f.client();
    start(&mut c);
    let before = c.checkpoint().unwrap();
    let assets = c.assets.clone();
    let active = c.active;
    let changed = [
        (path, {
            let mut bytes = save.clone();
            bytes[668] ^= 1;
            bytes
        }),
        ("Labels.txt", b"@LABELS\n2\nBefore\nAfter\n".to_vec()),
        (
            "Original/events.lua",
            b"-- authored test fixture\n".to_vec(),
        ),
    ];
    for (name, replacement) in changed {
        c.pick_scenario(path).unwrap();
        let file = f.0.join(name);
        let original = fs::read(&file).ok();
        fs::write(&file, replacement).unwrap();
        key(&mut c, "Enter");
        assert!(c.status.contains("changed"), "{name}: {}", c.status);
        assert!(matches!(c.modal, Some(Modal::ScenarioStart(_))));
        assert_eq!(c.checkpoint().unwrap(), before);
        assert_eq!(c.assets, assets);
        assert_eq!(c.active, active);
        if let Some(bytes) = original {
            fs::write(&file, bytes).unwrap();
        } else {
            fs::remove_file(&file).unwrap();
        }
    }
    c.pick_scenario(path).unwrap();
    key(&mut c, "Enter");
    assert_eq!(
        c.loaded
            .as_ref()
            .unwrap()
            .session
            .scenario_origin()
            .unwrap()
            .path,
        path
    );
}

#[test]
fn initialized_scenario_restore_rejects_changed_dependencies_atomically() {
    let f = Fixture::new();
    let path = f.0.join("Original/Test.sav");
    let mut bytes = engine::tests_support::synthetic_save_bytes();
    bytes[678] = 0;
    bytes[680] = 1;
    bytes[681] = 1;
    bytes[687] = 2;
    fs::write(&path, &bytes).unwrap();
    fs::write(f.0.join("Labels.txt"), "@LABELS\n2\nB.C.\nA.D.\n").unwrap();
    fs::write(
        f.0.join("Original/Events.txt"),
        "@IF\nTURN\nturn=Every\n@THEN\nTEXT\nMessage A\nENDTEXT\n@ENDIF\n",
    )
    .unwrap();
    let mut c = f.client();
    c.pick_scenario("Original/Test.sav").unwrap();
    let Some(Modal::ScenarioStart(choice)) = c.modal.clone() else {
        panic!("preflight");
    };
    c.start_scenario(&choice).unwrap();
    c.modal = None;
    let checkpoint = c.checkpoint().unwrap();
    assert!(checkpoint.starts_with("totengine-human 3\n"));
    let source = HumanSession::checkpoint_scenario(&checkpoint).unwrap();
    let assets = c.assets.clone();
    for name in [
        "Labels.txt",
        "Rules.txt",
        "Original/Events.txt",
        "Original/Test.sav",
        "units.bmp",
    ] {
        let file = f.0.join(name);
        let original = fs::read(&file).unwrap();
        let mut changed = original.clone();
        if name.ends_with(".txt") {
            changed.extend_from_slice(b"\n; changed dependency\n");
        } else {
            let n = changed.len();
            changed[n - 1] ^= 1;
        }
        fs::write(&file, changed).unwrap();
        assert!(
            c.restore_scenario(&source, &checkpoint).is_err(),
            "accepted changed {name}"
        );
        assert_eq!(
            c.checkpoint().unwrap(),
            checkpoint,
            "failed restore mutated the session for {name}"
        );
        assert_eq!(c.assets, assets);
        fs::write(file, original).unwrap();
    }
    fs::rename(&path, path.with_extension("saved-away")).unwrap();
    assert!(c.restore_scenario(&source, &checkpoint).is_err());
    assert_eq!(c.checkpoint().unwrap(), checkpoint);
    fs::rename(path.with_extension("saved-away"), path).unwrap();
    c.restore_scenario(&source, &checkpoint).unwrap();
    assert_eq!(c.checkpoint().unwrap(), checkpoint);
}

#[test]
fn private_scenario_snapshot_restores_after_source_replacement() {
    let f = Fixture::new();
    let path = "Original/Test.sav";
    let source = f.0.join(path);
    let original = engine::tests_support::synthetic_save_bytes();
    fs::write(&source, &original).unwrap();
    let mut c = f.client();
    c.pick_scenario(path).unwrap();
    key(&mut c, "Enter");
    let checkpoint = c.checkpoint().unwrap();
    let saves = f.saves();
    let private = saves.join(".scenario-inputs");
    assert!(!private.exists(), "starting a scenario writes no snapshot");

    fs::write(&source, b"replacement autosave").unwrap();
    key(&mut c, "Ctrl+s");
    edit(&mut c, "private");
    key(&mut c, "Enter");
    let text = storage::load(&saves, "private").unwrap();
    assert_eq!(text, checkpoint);
    assert_eq!(
        storage::scenario_snapshot(&saves, &text).unwrap().unwrap(),
        original
    );
    assert_eq!(storage::list(&saves), ["private"]);
    assert!(storage::save_scenario(&saves, "private", &text, b"different").is_err());

    let mut d = f.client();
    key(&mut d, "Ctrl+l");
    edit(&mut d, "private");
    key(&mut d, "Enter");
    assert_eq!(d.checkpoint().unwrap(), checkpoint, "{}", d.status);
    assert_eq!(fs::read(&source).unwrap(), b"replacement autosave");
    fs::remove_file(&source).unwrap();
    d.restore_scenario(&HumanSession::checkpoint_scenario(&text).unwrap(), &text)
        .unwrap();

    let origin = HumanSession::checkpoint_scenario(&text).unwrap();
    let assets = d.assets.clone();
    let rules = f.0.join("Rules.txt");
    let original_rules = fs::read(&rules).unwrap();
    fs::write(
        &rules,
        [original_rules.as_slice(), b"\n; changed\n"].concat(),
    )
    .unwrap();
    assert!(d.restore_scenario(&origin, &text).is_err());
    fs::write(&rules, original_rules).unwrap();

    let cached = fs::read_dir(private)
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    fs::write(cached, b"truncated private snapshot").unwrap();
    assert!(storage::save_scenario(&saves, "unpublished", &text, &original).is_err());
    assert_eq!(storage::list(&saves), ["private"]);
    fs::write(&source, original).unwrap();
    assert!(d.restore_scenario(&origin, &text).is_err());
    assert_eq!(d.checkpoint().unwrap(), checkpoint);
    assert_eq!(d.assets, assets);
}

/// #326: scenario event TEXT boxes open one at a time as pop-up dialogs on
/// the human's turn, after required choices, and each is logged once.
#[test]
fn scenario_event_texts_open_as_pop_ups_one_at_a_time() {
    let f = Fixture::new();
    let mut c = f.client();
    unlisted(&mut c);
    start(&mut c);
    let rules = tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../../engine/tests/fixtures/campaign-rules.txt"),
        include_str!("../../../engine/tests/fixtures/builtin-settings.txt")
    ));
    let events = engine::events::EventEngine::new(
        tot_kit::parse_events(&format!(
            "@IF\nTURN\nturn=Every\n@THEN\nTEXT\nFirst box.\n{}\nENDTEXT\n\
             TEXT\nSecond box.\nENDTEXT\nTEXT\nNo Broadcast\nhidden\nENDTEXT\n@ENDIF\n",
            "word ".repeat(40)
        ))
        .unwrap(),
    );
    c.loaded.as_mut().unwrap().session = HumanSession::scenario(
        "test.sav",
        &engine::tests_support::synthetic_save_bytes(),
        rules,
        Some(events),
        1,
        engine::campaign::AiPolicy::AiV1,
        9,
    )
    .unwrap();
    c.reset_notices();
    c.modal = None;
    research(&mut c);
    key(&mut c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(&mut c, "Enter");
    }
    ready(&mut c);
    research(&mut c);
    let Some(Modal::Notice { title, lines }) = &c.modal else {
        panic!("no event box: {:?} {}", c.modal.is_some(), c.status);
    };
    assert_eq!(*title, "Scenario event");
    assert_eq!(lines[0], "First box.");
    // The long line is word-wrapped to the dialog.
    assert!(lines.len() > 2 && lines.iter().all(|l| l.chars().count() <= 68));
    key(&mut c, "Enter");
    let Some(Modal::Notice { lines, .. }) = &c.modal else {
        panic!("second box did not follow");
    };
    assert_eq!(lines, &vec!["Second box.".to_string()]);
    key(&mut c, "Escape");
    // The restricted box had no triggering civilization: nothing more opens.
    assert!(c.modal.is_none());
    let logged: Vec<&str> = c.notice_log.iter().map(|(_, s)| s.as_str()).collect();
    assert!(logged.contains(&"Event: First box."), "{logged:?}");
    assert!(logged.contains(&"Event: Second box."), "{logged:?}");
    assert!(!logged.iter().any(|s| s.contains("hidden")));
}

#[test]
fn known_contacts_opens_from_key_and_advisor_menu_without_changing_the_game() {
    let f = Fixture::new();
    let mut bytes = engine::tests_support::synthetic_save_bytes();
    let civ_two = tot_kit::OFF_CIV_NAMES + 242 + 26;
    bytes[civ_two..civ_two + 9].copy_from_slice(b"Neighbors");
    let civ_three = civ_two + 242;
    bytes[civ_three..civ_three + 6].copy_from_slice(b"Hidden");
    let outgoing = tot_kit::OFF_CIV_PROPS + 3348 + 40;
    bytes[outgoing + 8..outgoing + 12].copy_from_slice(&5u32.to_le_bytes());
    let path = "Original/Contacts.sav";
    fs::write(f.0.join(path), bytes).unwrap();
    let mut c = f.client();
    c.pick_scenario(path).unwrap();
    key(&mut c, "Enter");
    ready(&mut c);
    research(&mut c);
    let checkpoint = c.checkpoint().unwrap();

    for open in [false, true] {
        if open {
            button(&mut c, "Foreign Minister");
        } else {
            key(&mut c, "F3");
        }
        assert!(matches!(c.modal, Some(Modal::Contacts)), "{}", c.status);
        let texts = c.frame().draws;
        for expected in ["Neighbors", "Peace"] {
            assert!(texts
                .iter()
                .any(|d| matches!(d, Draw::Text { text, .. } if text == expected)));
        }
        assert!(!texts
            .iter()
            .any(|d| matches!(d, Draw::Text { text, .. } if text == "Hidden")));
        key(&mut c, if open { "Enter" } else { "Escape" });
        assert!(c.modal.is_none());
        assert_eq!(c.checkpoint().unwrap(), checkpoint);
    }
}

#[test]
fn peace_proposal_can_go_back_and_resume_to_the_same_result() {
    for (attitude, label, expected) in [
        (50, "accept", TalksStage::Accepted),
        (51, "refuse", TalksStage::Refused),
    ] {
        let f = Fixture::new();
        let path = "Original/Peace.sav";
        fs::write(
            f.0.join(path),
            engine::tests_support::synthetic_peace_save(attitude),
        )
        .unwrap();
        let mut c = f.client();
        c.pick_scenario(path).unwrap();
        key(&mut c, "Enter");
        ready(&mut c);
        research(&mut c);
        key(&mut c, "F3");
        button(&mut c, "Offer Peace");
        button(&mut c, "Review peace proposal");
        key(&mut c, "Escape");
        assert!(matches!(
            c.view().unwrap().decision,
            Some(Decision::Talks {
                stage: TalksStage::Topics,
                ..
            })
        ));
        button(&mut c, "Review peace proposal");
        let pending = c.checkpoint().unwrap();
        button(&mut c, "Save game");
        edit(&mut c, label);
        key(&mut c, "Enter");
        assert_eq!(c.checkpoint().unwrap(), pending);

        let mut resumed = f.client();
        key(&mut resumed, "Ctrl+l");
        edit(&mut resumed, label);
        key(&mut resumed, "Enter");
        assert_eq!(resumed.checkpoint().unwrap(), pending);
        assert!(matches!(resumed.modal, Some(Modal::Talks)));
        button(&mut c, "Send peace proposal");
        button(&mut resumed, "Send peace proposal");
        assert_eq!(c.checkpoint().unwrap(), resumed.checkpoint().unwrap());
        assert!(
            matches!(resumed.view().unwrap().decision, Some(Decision::Talks { stage, .. }) if stage == expected)
        );
        button(&mut resumed, "Return to contacts");
        assert!(matches!(resumed.modal, Some(Modal::Contacts)));
        assert!(resumed.view().unwrap().decision.is_none());
    }
}

#[test]
fn scenario_game_over_shows_every_box_and_blocks_further_play() {
    let f = Fixture::new();
    let mut c = f.client();
    unlisted(&mut c);
    start(&mut c);
    let rules = tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../../engine/tests/fixtures/campaign-rules.txt"),
        include_str!("../../../engine/tests/fixtures/builtin-settings.txt")
    ));
    let events = engine::events::EventEngine::new(
        tot_kit::parse_events(
            "@IF\nTURN\nturn=Every\n@THEN\nTEXT\nTest victory.\nENDTEXT\n\
         ENDGAME\nendscreens=yes\nPLAYAVIFILE\nTest.avi\n@ENDIF\n",
        )
        .unwrap(),
    );
    c.loaded.as_mut().unwrap().session = HumanSession::scenario(
        "test.sav",
        &engine::tests_support::synthetic_save_bytes(),
        rules,
        Some(events),
        1,
        engine::campaign::AiPolicy::AiV1,
        9,
    )
    .unwrap();
    c.reset_notices();
    c.modal = None;
    research(&mut c);
    key(&mut c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(&mut c, "Enter");
    }
    ready(&mut c);
    assert_eq!(c.view().unwrap().phase, Phase::GameOver);
    assert!(!c.advancing);
    let checkpoint = c.checkpoint();
    for expected in ["Video not played: Test.avi", "Test victory."] {
        let Some(Modal::Notice { lines, .. }) = &c.modal else {
            panic!("missing {expected}: {}", c.status);
        };
        assert!(lines.join(" ").contains(expected), "{lines:?}");
        key(&mut c, "Enter");
    }
    // Then the end's own screen, with the author's last words first; no claim who has won but the objectives' verdict, for
    // which this author asks.
    let Some(Modal::Ending(screen)) = &c.modal else {
        panic!("no end: {}", c.status);
    };
    assert_eq!(screen.words, ["Test victory."]);
    assert!(screen.lines[0]
        .1
        .ends_with("The scenario's author ends the game here."));
    assert!(
        screen.lines.iter().any(|l| l.1.starts_with("Total Score")),
        "{:?}",
        screen.lines
    );
    assert!(!screen.lines.iter().any(|l| l.1.contains("ENDGAME")));
    let labels: Vec<_> = c.buttons().into_iter().map(|b| b.label).collect();
    assert_eq!(labels, ["Close [Enter]", "Start screen [Esc]"]);
    key(&mut c, "Enter");
    told_of_the_record(&mut c);
    assert!(c.modal.is_none());
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::Text { text, .. } if text.contains("Game over"))));
    key(&mut c, "Ctrl+n");
    for _ in 0..10 {
        input(&mut c, Input::Tick);
    }
    assert!(
        c.modal.is_none(),
        "terminal input must not open an end-turn confirmation"
    );
    assert_eq!(
        c.checkpoint(),
        checkpoint,
        "terminal client input cannot run another turn"
    );
    // The ordinary save flow stays accessible after the ending dialogs.
    c.action(Action::Save).unwrap();
    assert!(matches!(c.modal, Some(Modal::Save)));
    key(&mut c, "Escape");
    assert_eq!(c.checkpoint(), checkpoint);
}

/// An author who does not ask for the original's closing screens gets no verdict, and of a long text its end; with the list
/// of events there is no other box.
#[test]
fn an_end_by_an_event_shows_the_authors_words_and_no_verdict_of_ours() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let rules = tot_kit::parse_rules(&format!(
        "{}\n{}",
        include_str!("../../../engine/tests/fixtures/campaign-rules.txt"),
        include_str!("../../../engine/tests/fixtures/builtin-settings.txt")
    ));
    let long = "Years go by.\n".repeat(30);
    let events = format!(
        "@IF\nTURN\nturn=Every\n@THEN\nTEXT\n{long}^\nYou have won!!!\nENDTEXT\nENDGAME\n@ENDIF\n\
         @IF\nTURN\nturn=Every\n@THEN\nTEXT\nA party of soldiers is sighted.\nENDTEXT\n@ENDIF\n"
    );
    let events = engine::events::EventEngine::new(tot_kit::parse_events(&events).unwrap());
    c.loaded.as_mut().unwrap().session = HumanSession::scenario(
        "test.sav",
        &engine::tests_support::synthetic_save_bytes(),
        rules,
        Some(events),
        1,
        engine::campaign::AiPolicy::AiV1,
        9,
    )
    .unwrap();
    c.reset_notices();
    c.modal = None;
    research(&mut c);
    key(&mut c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(&mut c, "Enter");
    }
    ready(&mut c);
    let Some(Modal::Ending(screen)) = &c.modal else {
        panic!("no end: {}", c.status);
    };
    let lines: Vec<&str> = screen.lines.iter().map(|l| l.1.as_str()).collect();
    let words = &screen.words;
    assert_eq!(
        (words[0].as_str(), words[1].as_str()),
        ("…", "Years go by.")
    );
    assert_eq!(words.last().unwrap(), "You have won!!!");
    assert!(lines[0].ends_with("ends the game here."), "{lines:?}");
    // All of it stands above the button.
    let below = |y: &f64| *y > 575. && *y < 595.;
    let draws = c.frame().draws.into_iter();
    let mut texts = draws.filter_map(|d| match d {
        Draw::Text { y, text, .. } if lines.contains(&text.as_str()) => Some(y),
        _ => None,
    });
    assert!(!texts.any(|y| below(&y)));
    for word in ["Victory", "Defeat", "nobody wins", "ENDGAME"] {
        assert!(!lines.iter().any(|l| l.contains(word)), "{lines:?}");
    }
    key(&mut c, "Enter");
    told_of_the_record(&mut c);
    assert!(
        c.modal.is_none() && c.status.starts_with("Game over."),
        "{}",
        c.status
    );
    input(&mut c, Input::Tick);
    assert!(c.modal.is_none(), "shown once");
}

/// Write authored peace snapshots and matching checkpoints for real input tests
/// in a private copy of the installation.
#[test]
#[ignore]
fn installed_peace_input_fixture() {
    let home = PathBuf::from(std::env::var_os("CIVTOT_HOME").expect("private copied installation"));
    let out =
        PathBuf::from(std::env::var_os("TOTENGINE_PEACE_OUT").expect("private fixture output"));
    fs::create_dir_all(&out).unwrap();
    for (name, attitude) in [("accept", 50), ("refuse", 51)] {
        let path = format!("Original/peace-{name}.sav");
        let bytes = engine::tests_support::synthetic_peace_save(attitude);
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(home.join(&path))
            .unwrap();
        std::io::Write::write_all(&mut file, &bytes).unwrap();
        let (resources, files) = crate::resources::Resources::load_scenario(&home, &path).unwrap();
        let identity = resources.scenario_identity();
        let session = HumanSession::scenario_initialized_current(
            engine::human::ScenarioInput {
                path: &files.path,
                snapshot: &files.bytes,
                rules: resources.rules,
                events: files.events.first.map(engine::events::EventEngine::new),
            },
            1,
            engine::campaign::AiPolicy::BuiltIn1,
            7,
            &identity,
        )
        .unwrap();
        fs::write(
            out.join(format!("peace-{name}.cth")),
            session.checkpoint(&identity),
        )
        .unwrap();
    }
}

/// Private fixture author for real browser/SDL input on the ENDGAME route.
#[test]
#[ignore]
fn installed_victory_input_fixture() {
    let home = std::env::var("CIVTOT_HOME").expect("private copied install");
    let out = PathBuf::from(std::env::var("TOTENGINE_VICTORY_OUT").expect("private output"));
    fs::create_dir_all(&out).unwrap();
    let mut c = Client::new(home, out.join("saves"));
    c.pick_scenario("Original/Victory.sav").unwrap();
    let Some(Modal::ScenarioStart(choice)) = c.modal.clone() else {
        panic!("preflight");
    };
    c.start_scenario(&choice).unwrap();
    let initial = c.view().unwrap();
    fs::write(out.join("victoryinitial.cth"), c.checkpoint().unwrap()).unwrap();
    fs::write(out.join("saved-view.json"),serde_json::to_string_pretty(&serde_json::json!({
        "initial_seen_tiles":initial.observation.seen.iter().filter(|t|t.is_some()).count(),
        "initial_units":initial.observation.units.iter().map(|u|u.index).collect::<Vec<_>>(),
        "initial_cities":initial.observation.cities.iter().map(|c|(c.index,c.size)).collect::<Vec<_>>(),
        "research_pending":matches!(initial.decision,Some(engine::human::Decision::Research {..})),
    })).unwrap()+"\n").unwrap();
    c.modal = None;
    ready(&mut c);
    research(&mut c);
    assert_eq!(c.view().unwrap().phase, Phase::Human);
    let captured = c.loaded.as_ref().unwrap().session.initializer().unwrap();
    fs::write(
        out.join("initializer.json"),
        serde_json::to_string_pretty(&serde_json::json!({
            "schema": captured.schema(), "checkpoint_format": 3, "profile": captured.profile(),
            "mode": format!("{:?}", captured.mode), "human": captured.human,
            "initial_phase": format!("{:?}", captured.phase), "cursor": captured.cursor,
            "saved_turn": captured.saved_turn, "saved_player": captured.player_civ,
            "saved_active": captured.active_civ, "multiplayer": captured.multiplayer,
            "seed": captured.source.seed, "policy": captured.policy.to_string(),
            "snapshot_fingerprint": format!("{:016x}", captured.source.fingerprint),
            "initial_world": format!("{:016x}", captured.initial_world),
            "initial_knowledge": format!("{:016x}", captured.initial_knowledge),
            "input_events": format!("{:016x}", captured.input_events),
            "initial_events": format!("{:016x}", captured.initial_events),
                    "initial_rng": captured.initial_rng,
                    "initial_rng_draws": captured.initial_rng_draws,
        }))
        .unwrap()
            + "\n",
    )
    .unwrap();
    fs::write(out.join("victorystart.cth"), c.checkpoint().unwrap()).unwrap();
    key(&mut c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(&mut c, "Enter");
    }
    ready(&mut c);
    assert_eq!(c.view().unwrap().phase, Phase::GameOver);
    fs::write(out.join("victoryend.cth"), c.checkpoint().unwrap()).unwrap();
    for _ in 0..3 {
        key(&mut c, "Enter");
    }
    assert!(c.modal.is_none());
    assert!(c
        .view()
        .unwrap()
        .observation
        .units
        .iter()
        .any(|u| u.owner == c.view().unwrap().observation.civ && u.moves_left > 0));
    key(&mut c, "Ctrl+n");
    assert!(
        c.modal.is_none(),
        "terminal movable units must not open an end-turn confirmation"
    );
}

/// #337 (owner 2026-11-19, re-placed by decision 0009): from 16:9 a side
/// column below the band holds the messages, replacing the dock and the
/// new-messages overlay; 4:3 and 16:10 keep the dock. Presentation only.
#[test]
fn wide_stage_moves_messages_into_a_side_column() {
    let f = Fixture::new();
    let mut c = f.client();
    unlisted(&mut c);
    let display = |c: &mut Client, width: u32| {
        let id = c.receipts.len() as u64 + 1;
        c.input(
            c.revision.saturating_sub(3),
            id,
            Input::Display {
                width,
                fullscreen: true,
                tall: 768.,
            },
        )
        .unwrap();
    };
    start(&mut c);
    founding(&mut c);
    // Dock and overlay on, so the wide layout visibly takes them over.
    c.enhancements.message_dock = true;
    c.enhancements.notice_overlay = true;
    let before = c.checkpoint().unwrap();
    c.notice_log = vec![
        (1, "Rome grew".into()),
        (
            2,
            "A long message that does not fit on one side-column line".into(),
        ),
        (2, "Veii built Warriors".into()),
    ];
    let now = c.view().unwrap().observation.turn;
    c.notice_log = c
        .notice_log
        .iter()
        .map(|(t, l)| (now - 2 + t, l.clone()))
        .collect();
    c.notice_turn = Some(now);
    c.notice_unread = true;
    let texts = |c: &mut Client| -> Vec<(f64, String)> {
        c.frame()
            .draws
            .iter()
            .filter_map(|d| match d {
                Draw::Text { x, text, .. } => Some((*x, text.clone())),
                _ => None,
            })
            .collect()
    };
    let all = |c: &mut Client| {
        c.buttons()
            .into_iter()
            .filter(|b| matches!(b.action, Action::Messages) && b.label.starts_with("All messages"))
            .map(|b| b.x)
            .collect::<Vec<_>>()
    };
    // In the column they stand behind "More", for the standard AI can be called in every game.
    let more = |c: &mut Client| {
        let keys = c.buttons().into_iter();
        keys.filter(|b| b.label == "More").count()
    };
    // 4:3 and 16:10: no side column; the dock and overlay as before.
    for width in [1024, 1228] {
        display(&mut c, width);
        assert_eq!(c.side_x(), None, "{width}");
        assert_eq!(c.map_rect().2, chrome::MAP.2 + f64::from(width) - 1024.);
        assert!(c.notice_overlay(), "{width}");
        let (mx, _, mw, _) = c.map_rect();
        assert_eq!(
            all(&mut c),
            vec![mx + mw - 232. + 6.],
            "{width}: the dock's button"
        );
    }
    // 16:9 full screen: the side column.
    display(&mut c, 1365);
    let sx = c.side_x().unwrap();
    assert!(!c.notice_overlay(), "the side column replaces the overlay");
    assert_eq!(
        all(&mut c),
        Vec::<f64>::new(),
        "no All messages beside the column"
    );
    assert_eq!(more(&mut c), 1);
    let side: Vec<String> = texts(&mut c)
        .into_iter()
        .filter(|(x, _)| *x == sx + 6.)
        .map(|(_, t)| t)
        .collect();
    assert_eq!(side[0], format!("Turn {now} — new messages"));
    // This turn's lines wrap in full, in order; earlier ones follow.
    let at = |s: &str| side.iter().position(|t| t == s).unwrap_or(usize::MAX);
    assert!(
        at("A long message that does not") < at("Veii built Warriors"),
        "{side:?}"
    );
    assert!(
        side.iter().any(|t| t == "fit on one side-column line"),
        "{side:?}"
    );
    assert!(
        at("Earlier") < at(&format!("T{} Rome grew", now - 1)),
        "{side:?}"
    );
    // The All messages button opens the log.
    button(&mut c, "More");
    button(&mut c, "All messages");
    assert!(matches!(c.modal, Some(Modal::Messages)));
    key(&mut c, "Escape");
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "the side column is presentation"
    );
}

#[test]
fn band_focus_is_visible_and_end_only_covers_the_end_prompt() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    assert!(c.moving, "{}", c.status);
    // While units wait the key of the turn is there all the same; it says so, and asks before it ends the turn.
    let key_of = |c: &Client| {
        let mut all = c.buttons().into_iter();
        all.find(|b| matches!(b.action, Action::End)).unwrap()
    };
    assert!(key_of(&c).label.contains("wait"));
    let before = c.checkpoint().unwrap();
    c.action(Action::End).unwrap();
    assert!(matches!(c.modal, Some(Modal::Confirm { .. })));
    key(&mut c, "Escape");
    assert_eq!(c.checkpoint().unwrap(), before);
    input(&mut c, Input::Click { x: 260., y: 126. });
    assert!(
        !matches!(c.modal, Some(Modal::Confirm { .. })),
        "the mode caption must not start End Turn"
    );
    // A focused band key draws a gold ring; the band's custom chrome skips
    // the generic button fill.
    let band = c
        .buttons()
        .iter()
        .position(|b| {
            b.y >= super::chrome::MENU_H && b.y < super::chrome::MENU_H + super::chrome::BAND_H
        })
        .expect("band control");
    let b = c.buttons()[band].clone();
    c.focus_button = band;
    assert!(c.frame().draws.iter().any(|d| matches!(
        d,
        Draw::Rect { x, y, w, h, color }
            if *x == b.x && *y == b.y && *w == b.w && *h == 2. && color == style::gold()
    )));
    // Once every unit has orders, the real End of Turn prompt is actionable.
    for _ in 0..10 {
        if !c.moving {
            break;
        }
        c.action(Action::Skip).unwrap();
    }
    assert!(
        key_of(&c).label == "End turn [Ctrl+N]",
        "the idle End of Turn prompt stays actionable: {}",
        c.status
    );
}

#[test]
fn food_storage_marks_debt_deficit_and_blocked_growth() {
    assert_eq!(
        super::city::growth_text(-1, 2, 20, false).0,
        "Food debt: famine pending"
    );
    assert_eq!(
        super::city::growth_text(4, -1, 20, false).0,
        "Food deficit: starvation risk"
    );
    assert_eq!(
        super::city::growth_text(4, 2, 20, true).0,
        "Growth requires improvement"
    );
    assert_eq!(
        super::city::growth_text(4, 2, 20, false).0,
        "Next Citizen: 8 turns"
    );
    assert_eq!(
        super::city::growth_text(20, 0, 20, false).0,
        "Next Citizen: —"
    );
    assert!(super::city::growth_text(-1, 2, 20, false).1);
}

#[test]
fn installed_ph_auto2_city_title_uses_the_original_people_table() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let f = Fixture::new();
    let mut c = Client::new(home, f.0.join("ph-auto2-city-saves"));
    c.pick_scenario("Original/Ph_Auto2.SAV").unwrap();
    let Some(Modal::ScenarioStart(choice)) = c.modal.clone() else {
        panic!("preflight");
    };
    c.start_scenario(&choice).unwrap();
    c.modal = None;
    ready(&mut c);
    research(&mut c);
    open_city(&mut c);
    let texts = c
        .frame()
        .draws
        .into_iter()
        .filter_map(|d| match d {
            Draw::Text { text, .. } => Some(text),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(
        texts.iter().any(|t| t == "Population 30,000"),
        "Madrid is size 2: {texts:?}"
    );
}

#[test]
fn city_resource_detail_rows_stay_inside_the_panel() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    open_city(&mut c);
    let bottom = super::city::RESOURCES.1 + super::city::RESOURCES.3;
    let draws = c.frame().draws;
    for prefix in ["Trade ", "Happy ", "Upkeep "] {
        let y = draws
            .iter()
            .find_map(|d| match d {
                Draw::Text { y, text, .. } if text.starts_with(prefix) => Some(*y),
                _ => None,
            })
            .unwrap_or_else(|| panic!("{prefix} row missing"));
        assert!(
            y + f64::from(style::TYPE_SMALL) <= bottom,
            "{prefix} row at {y} leaves the resources panel ending at {bottom}"
        );
    }
}

#[test]
fn moving_observation_exposes_only_the_viewers_nationality() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let o = &c.view().unwrap().observation;
    assert!(
        !o.civ_names[o.civ as usize].is_empty(),
        "the viewer keeps its own nationality"
    );
    assert!(
        o.civ_names
            .iter()
            .enumerate()
            .all(|(slot, name)| slot == o.civ as usize || name.is_empty()),
        "foreign nationalities stay out of the filtered observation: {:?}",
        o.civ_names
    );
}

#[test]
fn loaded_modal_uses_the_stone_frame() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    key(&mut c, "F6");
    let draws = c.frame().draws;
    assert!(draws
        .iter()
        .any(|d| matches!(d, Draw::Tile { sprite, .. } if sprite == "band")));
    assert!(!draws.iter().any(|d| matches!(
        d,
        Draw::Rect { x, y, color, .. } if *x == 180. && *y == 105. && color == style::gold()
    )));
}

/// Ships for the client tests (#637): the fixture rules' unbuildable `Unit 3`
/// becomes a ship holding two, and `Unit 4` a one-move Trireme. A generated
/// game never builds either, so nothing else in the run changes.
fn ship_fixture() -> Fixture {
    let f = Fixture::new();
    let path = f.rules_root().join("Rules.txt");
    let rules = fs::read_to_string(&path).unwrap();
    let rules = rules
        .replace(
            "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
            "Unit 3, nil, 2, 3., 0, 1a, 2d, 1h, 1f, 2, 2, 0, no, 000000000000000",
        )
        .replace(
            "Unit 4, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
            "Unit 4, nil, 2, 1., 0, 1a, 1d, 1h, 1f, 2, 2, 0, no, 000000000100000",
        );
    fs::write(&path, rules).unwrap();
    f
}

/// A unit for [`sea_scene`]: type, owner (`None`: the human), tile offset
/// from the patch's centre, and whether it is aboard the scene's first unit.
type SceneUnit = (u8, Option<u8>, (i32, i32), bool);

/// A patch of open ocean far from every unit and city, with `land` turned to
/// grassland, and `units` put on it in order. Returns the patch's centre and
/// the new units' entities.
fn sea_scene(
    c: &mut Client,
    land: &[(i32, i32)],
    units: &[SceneUnit],
) -> ((u16, u16), Vec<Entity>) {
    let human = c.view().unwrap().observation.civ;
    let mut placed = Vec::new();
    let mut centre = (0, 0);
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let (wd, ht) = (w.map.stored_w as i32 * 2, w.map.stored_h as i32);
            let far = |x: i32, y: i32| {
                w.units
                    .iter()
                    .filter(|u| u.id != 0)
                    .map(|u| (u.x, u.y))
                    .chain(
                        w.cities
                            .iter()
                            .filter(|c| c.city_id != 0)
                            .map(|c| (c.x, c.y)),
                    )
                    .all(|(ux, uy)| {
                        (i32::from(ux) - x).abs() > 14 || (i32::from(uy) - y).abs() > 10
                    })
            };
            let (cx, cy) = (8..ht - 8)
                .flat_map(|y| (10..wd - 10).map(move |x| (x, y)))
                .find(|&(x, y)| (x + y) % 2 == 0 && far(x, y))
                .expect("an empty patch of map");
            centre = (cx as u16, cy as u16);
            let tile = |(dx, dy): (i32, i32)| ((cx + dx) as u16, (cy + dy) as u16);
            for dy in -5..=5 {
                for dx in -8..=8 {
                    if let Some(i) = w.map.stored_index(tile((dx, dy)).0, tile((dx, dy)).1) {
                        w.map.terrain[i] = engine::movement::OCEAN_TERRAIN;
                    }
                }
            }
            for &at in land {
                let (x, y) = tile(at);
                let i = w.map.stored_index(x, y).unwrap();
                w.map.terrain[i] = 2; // Grassland
                w.map.owner[i] = human; // no hut
            }
            let template = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            let first = w.units.len();
            for &(type_id, owner, at, aboard) in units {
                let owner = owner.unwrap_or(human);
                let (x, y) = tile(at);
                let mut u = template.clone();
                u.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
                (u.type_id, u.owner, u.x, u.y) = (type_id, owner, x, y);
                (u.damage, u.veteran, u.goto, u.is_leader) = (0, false, None, false);
                u.stack_pos = w.tile_stack(x, y).len() as u16;
                u.moves_left = w.movement_allowance(rules, usize::from(type_id), owner, 0);
                (u.orders, u.carrier) = if aboard {
                    (engine::unit_orders::SENTRY, Some(first as u16))
                } else {
                    (engine::unit_orders::NONE, None)
                };
                placed.push(Entity {
                    slot: w.units.len(),
                    id: u.id,
                });
                w.units.push(u);
            }
        });
    c.refresh();
    (centre, placed)
}

fn unit_tile(c: &Client, e: Entity) -> Option<(u16, u16)> {
    c.view()
        .unwrap()
        .observation
        .units
        .iter()
        .find(|u| u.index == e.slot)
        .map(|u| (u.x, u.y))
}

/// #803: an own land unit at the centre of a strip of land with a rival's unit
/// beside it and beside the tile to the east. The unit is active, moving, and
/// holds a full point.
pub(super) fn zone_scene(c: &mut Client) -> ((u16, u16), Entity) {
    let human = c.view().unwrap().observation.civ;
    let enemy = if human == 1 { 2 } else { 1 };
    let (at, units) = sea_scene(
        c,
        &[(-4, 0), (-2, 0), (0, 0), (2, 0), (4, 0), (1, 1)],
        &[(3, None, (0, 0), false), (3, Some(enemy), (1, 1), false)],
    );
    c.active = Some(units[0]);
    c.moving = true;
    (at, units[0])
}

/// What the zone-of-control box says, and that the unit neither moved nor paid.
pub(super) fn assert_zone_box(c: &Client, at: (u16, u16), unit: Entity, line: &str) {
    match &c.modal {
        Some(Modal::Notice { title, lines }) => {
            assert_eq!(*title, "Civ Rules: Zones of Control");
            assert!(lines.iter().any(|l| l == line), "{lines:?}");
        }
        _ => panic!("the box opens: {}", c.status),
    }
    assert!(texts_of(c).iter().any(|t| t == line), "the box is drawn");
    let v = c.view().unwrap();
    let u = v.observation.units.iter().find(|u| u.index == unit.slot);
    let u = u.expect("the unit is there");
    assert_eq!((u.x, u.y, u.moves_left), (at.0, at.1, 3));
}

/// A step from one tile beside a rival's unit to another is refused and says
/// why, spending nothing; a step away goes through (#803).
#[test]
fn a_step_between_zones_of_control_is_refused_with_the_reason() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let (at, unit) = zone_scene(&mut c);
    key(&mut c, "6");
    assert_zone_box(
        &c,
        at,
        unit,
        "A unit may not step from one square next to a rival's unit",
    );
    assert_eq!(c.status, engine::movement::ZONE_REFUSED);
    key(&mut c, "Enter");
    assert!(c.modal.is_none());
    assert_eq!(c.active, Some(unit), "the unit still waits for its order");
    c.moving = true;
    key(&mut c, "4");
    assert!(c.modal.is_none(), "{}", c.status);
    assert_eq!(unit_tile(&c, unit), Some((at.0 - 2, at.1)));
}

/// The box speaks the original's words when the player's `Game.txt` has them.
#[test]
fn the_zone_box_reads_the_installs_words() {
    let f = Fixture::new();
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@ZOC\n@width=440\n@title=Zones\nStay where\nyou are.\n^\n^Unless exempt.\n\n@AMPHIB\nNo.\n",
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    let (at, unit) = zone_scene(&mut c);
    key(&mut c, "6");
    assert_zone_box(&c, at, unit, "Unless exempt.");
    assert!(!texts_of(&c).iter().any(|t| t == "No." || t.contains('^')));
}

/// A Go To that meets a zone of control stops there, awake, and says why; one
/// that cannot take its first step is refused (#803).
#[test]
fn a_go_to_stopped_by_a_zone_of_control_says_so() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let (at, unit) = zone_scene(&mut c);
    let to = (at.0 + 4, at.1);
    assert_eq!(
        c.order(Command::GoTo { unit, to }),
        Err(engine::movement::ZONE_REFUSED.to_string())
    );
    assert_zone_box(
        &c,
        at,
        unit,
        "A unit may not step from one square next to a rival's unit",
    );
    key(&mut c, "Enter");
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| {
        w.units[unit.slot].x = at.0 - 4;
        w.units[unit.slot].moves_left = 9;
    });
    c.refresh();
    c.order(Command::GoTo { unit, to }).unwrap();
    assert_zone_box(
        &c,
        at,
        unit,
        "A unit may not step from one square next to a rival's unit",
    );
    assert_eq!(c.status, "goto-zone");
    assert_eq!(c.active, Some(unit));
}

/// A step the unit cannot fully pay may fail the original's roll: the client
/// says that the unit stayed and is done (#803).
#[test]
fn a_failed_partial_move_says_so() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let (at, units) = sea_scene(&mut c, &[(0, 0), (2, 0)], &[(3, None, (0, 0), false)]);
    let unit = units[0];
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, rules| {
        let i = w.map.stored_index(at.0 + 2, at.1).unwrap();
        w.map.terrain[i] = 5; // Mountains
        let cost = 3 * rules.terrain_move_cost(5).unwrap();
        w.units[unit.slot].moves_left = 1;
        w.combat_rng = (1..)
            .map(engine::combat::CrtRand::new)
            .find(|r| r.clone().rand() % cost >= 1)
            .unwrap();
    });
    c.refresh();
    c.active = Some(unit);
    c.moving = true;
    key(&mut c, "6");
    assert_eq!(c.status, "movement exhausted");
    assert!(c.feedback().contains("the unit stays"), "{}", c.feedback());
    assert_eq!(unit_tile(&c, unit), Some(at));
    let v = c.view().unwrap();
    let u = v.observation.units.iter().find(|u| u.index == unit.slot);
    assert_eq!(u.unwrap().moves_left, 0);
}

/// #637: the ship paths of the shared client. A loaded ship steered onto
/// empty land offers landfall (cancel is inert, accept lands one unit);
/// U wakes the cargo and makes it active; steering onto an enemy ship asks
/// for a naval attack; the map draws a stack's head, the ship.
#[test]
fn ships_land_unload_and_attack_through_the_shared_ui() {
    use engine::player::OrderResult;
    let f = ship_fixture();
    let mut c = f.client();
    // The box of ours, for whoever wants it.
    c.options.ask_attacks = true;
    start(&mut c);
    let human = c.view().unwrap().observation.civ;
    let enemy = if human == 1 { 2 } else { 1 };
    let (at, units) = sea_scene(
        &mut c,
        &[(2, 0)],
        &[
            (3, None, (0, 0), false),
            (2, None, (0, 0), true),
            (2, None, (0, 0), true),
            (3, Some(enemy), (-2, 0), false),
        ],
    );
    let [ship, first, second, foe] = units[..] else {
        unreachable!()
    };
    let (shore, west) = ((at.0 + 2, at.1), (at.0 - 2, at.1));
    assert_eq!(unit_tile(&c, foe), Some(west), "the enemy ship is in sight");

    // The ship is drawn above its cargo; an active cargo unit is drawn instead.
    c.active = None;
    let v = c.view().unwrap();
    let head = |c: &Client| {
        c.display_units(&v)
            .into_iter()
            .find(|u| (u.x, u.y) == at)
            .unwrap()
            .index
    };
    assert_eq!(head(&c), ship.slot);
    c.active = Some(first);
    assert_eq!(head(&c), first.slot);

    c.active = Some(ship);
    c.moving = true;
    let before = c.checkpoint();
    key(&mut c, "6");
    match &c.modal {
        Some(Modal::Confirm { command, label, .. }) => {
            assert_eq!(
                *command,
                Command::Landfall {
                    unit: ship,
                    to: shore
                }
            );
            assert_eq!(
                label,
                "Shall we disembark, Sire, and leave the ships behind?"
            );
        }
        _ => panic!("a loaded ship at the shore offers landfall: {}", c.status),
    }
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    assert_eq!(c.checkpoint(), before, "Stay With Ships sends nothing");
    assert_eq!(unit_tile(&c, first), Some(at));

    key(&mut c, "6");
    key(&mut c, "Enter");
    let ashore: Vec<_> = [first, second]
        .into_iter()
        .filter(|&e| unit_tile(&c, e) == Some(shore))
        .collect();
    assert_eq!(ashore.len(), 1, "one unit steps ashore: {}", c.status);
    assert_eq!(unit_tile(&c, ship), Some(at), "the ship stays at sea");
    let aboard = if ashore[0] == first { second } else { first };

    c.active = Some(ship);
    c.moving = true;
    key(&mut c, "u");
    assert_eq!(
        c.view().unwrap().observation.last_result,
        Some(OrderResult::Unloaded(Some(aboard.slot)))
    );
    assert_eq!(c.active, Some(aboard), "the woken cargo becomes active");

    c.active = Some(ship);
    c.moving = true;
    key(&mut c, "4");
    match &c.modal {
        Some(Modal::Confirm { command, label, .. }) => {
            assert_eq!(
                *command,
                Command::Move {
                    unit: ship,
                    to: west
                }
            );
            assert_eq!(label, "Confirm naval attack?");
        }
        _ => panic!("an enemy ship is attacked after confirmation: {}", c.status),
    }
    key(&mut c, "Enter");
    assert!(
        matches!(
            c.view().unwrap().observation.last_result,
            Some(OrderResult::Attacked { .. })
        ),
        "{}",
        c.status
    );
}

/// #637: a Trireme that spends its last move in open ocean and sinks opens
/// the client's Trireme notice.
#[test]
fn a_trireme_lost_at_sea_opens_the_notice() {
    let f = ship_fixture();
    let mut c = f.client();
    start(&mut c);
    let (_, units) = sea_scene(&mut c, &[], &[(4, None, (0, 0), false)]);
    let trireme = units[0];
    // The next CRT draw is even: with the fixture's chance 2 the roll is 0.
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| w.combat_rng = engine::combat::CrtRand::new(0));
    c.active = Some(trireme);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        matches!(
            c.view().unwrap().observation.last_result,
            Some(engine::player::OrderResult::LostAtSea {
                after_attack: false
            })
        ),
        "{}",
        c.status
    );
    assert_eq!(unit_tile(&c, trireme), None, "the Trireme is gone");
    match &c.modal {
        Some(Modal::Notice { title, .. }) => assert_eq!(*title, "Triremes"),
        _ => panic!("the Trireme notice opens: {}", c.status),
    }
}

/// #564: an aircraft that spends its last move away from a city, airbase or
/// Carrier crashes, and the client opens its fuel notice. The fixture's
/// unbuildable `Unit 3` becomes a one-move aircraft of range 1.
#[test]
fn an_aircraft_out_of_fuel_opens_the_notice() {
    let f = Fixture::new();
    let path = f.rules_root().join("Rules.txt");
    let rules = fs::read_to_string(&path).unwrap().replace(
        "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
        "Unit 3, nil, 1, 1., 1, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
    );
    fs::write(&path, rules).unwrap();
    let mut c = f.client();
    start(&mut c);
    let (_, units) = sea_scene(&mut c, &[], &[(3, None, (0, 0), false)]);
    let plane = units[0];
    c.active = Some(plane);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        matches!(
            c.view().unwrap().observation.last_result,
            Some(engine::player::OrderResult::OutOfFuel {
                after_attack: false
            })
        ),
        "{}",
        c.status
    );
    assert_eq!(unit_tile(&c, plane), None, "the aircraft is gone");
    match &c.modal {
        Some(Modal::Notice { title, .. }) => assert_eq!(*title, "Fuel"),
        _ => panic!("the fuel notice opens: {}", c.status),
    }
}

/// #823: an aircraft can attack a stack at sea from an ocean tile. The move
/// commits when SDI turns the missile back or the blast goes through.
#[test]
fn battle_missile_from_ocean_reports_the_outcome_in_the_shared_client() {
    let f = ship_fixture();
    let path = f.rules_root().join("Rules.txt");
    let rules = fs::read_to_string(&path).unwrap().replace(
        "Unit 4, nil, 2, 1., 0, 1a, 1d, 1h, 1f, 2, 2, 0, no, 000000000100000",
        "Unit 4, nil, 1, 4., 1, 99a, 0d, 1h, 3f, 2, 0, 0, no, 001000000000000",
    );
    fs::write(&path, rules).unwrap();
    for intercepted in [false, true] {
        let mut c = f.client();
        // The box of ours, for whoever wants it.
        c.options.ask_attacks = true;
        start(&mut c);
        let human = c.view().unwrap().observation.civ;
        let enemy = if human == 1 { 2 } else { 1 };
        let (at, units) = sea_scene(
            &mut c,
            &[(2, 2)],
            &[
                (4, None, (0, 0), false),
                (3, Some(enemy), (2, 0), false),
                (0, Some(enemy), (2, 2), false),
            ],
        );
        let [missile, defender, settlers] = units[..] else {
            unreachable!()
        };
        let to = (at.0 + 2, at.1);
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_world_for_tests(|w, rules| {
            let city = w.found_city(rules, settlers.slot).unwrap();
            w.units[settlers.slot].id = 0;
            w.cities[city].size = 5;
            if intercepted {
                let sdi = engine::nuclear::SDI_DEFENSE;
                w.cities[city].buildings[sdi / 8] |= 1 << (sdi % 8);
            }
        });
        c.refresh();
        assert_eq!(unit_tile(&c, defender), Some(to));
        c.active = Some(missile);
        c.moving = true;
        key(&mut c, "6");
        assert!(
            matches!(&c.modal, Some(Modal::Confirm { command: Command::Move { unit, to: target }, .. })
                if *unit == missile && *target == to),
            "{}",
            c.status
        );
        key(&mut c, "Enter");
        assert_eq!(
            c.view().unwrap().observation.last_result,
            Some(engine::player::OrderResult::MissileStrike { intercepted })
        );
        assert_eq!(unit_tile(&c, missile), None);
        assert_eq!(
            matches!(
                c.modal,
                Some(Modal::Notice {
                    title: "SDI Defense",
                    ..
                })
            ),
            intercepted
        );
    }
}

/// #564: a helicopter (an air unit of range 0, here the fixture's `Unit 3`)
/// beside an undefended enemy city asks to capture it, as a land unit does,
/// and takes it; a fixed-wing aircraft (`Unit 4`, range 1) is refused with
/// the original's OCCUPY and stays put.
#[test]
fn a_helicopter_captures_an_undefended_city_but_a_fighter_may_not() {
    let f = Fixture::new();
    let path = f.rules_root().join("Rules.txt");
    let rules = fs::read_to_string(&path)
        .unwrap()
        .replace(
            "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
            "Unit 3, nil, 1, 2., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
        )
        .replace(
            "Unit 4, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
            "Unit 4, nil, 1, 2., 1, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
        );
    fs::write(&path, rules).unwrap();
    let mut c = f.client();
    // The box of ours, for whoever wants it.
    c.options.ask_attacks = true;
    start(&mut c);
    let human = c.view().unwrap().observation.civ;
    let enemy = if human == 1 { 2 } else { 1 };
    let (at, units) = sea_scene(
        &mut c,
        &[(2, 0)],
        &[(4, None, (0, 0), false), (3, None, (0, 0), false)],
    );
    let city_at = (at.0 + 2, at.1);
    // The enemy founds the city with Settlers, used up by the founding.
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, enemy);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("the enemy founds a city");
            w.units[slot].id = 0;
            w.cities[city].size = 3; // a size-1 city would be destroyed
        });
    c.refresh();
    assert!(c
        .view()
        .unwrap()
        .observation
        .cities
        .iter()
        .any(|c| (c.x, c.y) == city_at && c.owner == enemy));
    let (fighter, helicopter) = (units[0], units[1]);
    c.active = Some(fighter);
    c.moving = true;
    key(&mut c, "6");
    assert!(c.modal.is_none(), "no capture is offered");
    assert_eq!(c.status, "Only ground units may occupy an enemy city.");
    assert_eq!(unit_tile(&c, fighter), Some(at));
    c.active = Some(helicopter);
    c.moving = true;
    key(&mut c, "6");
    match &c.modal {
        Some(Modal::Confirm { command, label, .. }) => {
            assert!(matches!(command, Command::Occupy { .. }), "{command:?}");
            assert_eq!(label, "Confirm capture of the undefended city?");
        }
        _ => panic!("the helicopter offers the capture: {}", c.status),
    }
    // The confirmation names what a capture can do, and disclaims nothing that runs.
    let shown = texts_of(&c);
    for line in CAPTURE_EFFECTS {
        assert!(shown.iter().any(|t| t == line), "{line}");
    }
    assert!(!shown.iter().any(|t| t.contains("not implemented")));
    key(&mut c, "Enter");
    assert!(
        matches!(
            c.view().unwrap().observation.last_result,
            Some(engine::player::OrderResult::Occupied { razed: false, .. })
        ),
        "{}",
        c.status
    );
    assert_eq!(unit_tile(&c, helicopter), Some(city_at));
    let owner = c
        .view()
        .unwrap()
        .observation
        .cities
        .iter()
        .find(|c| (c.x, c.y) == city_at)
        .map(|c| c.owner);
    assert_eq!(owner, Some(human));
}

/// #564: P and L through the shared client. The fixture's unbuildable
/// `Unit 3` becomes a paratrooper; a moved one gets the original's rules
/// notice, an unmoved one in a city picks a target and drops (an ocean or
/// distant target is explained), and L lists the cities with airports,
/// explains the refusals and airlifts the unit once per city per turn.
#[test]
fn paradrop_and_airlift_follow_the_original_dialogs() {
    let f = Fixture::new();
    let path = f.rules_root().join("Rules.txt");
    let rules = fs::read_to_string(&path).unwrap().replace(
        "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
        "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000100000000",
    );
    fs::write(&path, rules).unwrap();
    let mut rules = tot_kit::parse_rules(&fs::read_to_string(&path).unwrap());
    let cosmic = rules.sections.get_mut("COSMIC").unwrap();
    cosmic.rows[19] = vec!["4".into()];
    cosmic.raw_lines[19] = "4 ; authored paradrop range".into();
    fs::write(&path, tot_kit::emit_rules(&rules)).unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    // A patch of ocean with land at (0,0), (2,0), (4,0) and (8,0); cities on
    // the first two, each with an Airport; the paratrooper in the first.
    let (centre, units) = sea_scene(
        &mut c,
        &[(0, 0), (2, 0), (4, 0)],
        &[(3, None, (0, 0), false), (3, None, (0, 0), false)],
    );
    let (trooper, lifted, (cx, cy)) = (units[0], units[1], centre);
    let human = c.view().unwrap().observation.civ;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let template = w.cities.iter().find(|c| c.city_id != 0).unwrap().clone();
            for (n, dx) in [0i32, 2].into_iter().enumerate() {
                let mut city = template.clone();
                (city.x, city.y, city.owner) = ((i32::from(cx) + dx) as u16, cy, human as _);
                city.city_id = w.cities.iter().map(|c| c.city_id).max().unwrap() + 1 + n as u32;
                city.flags &= !engine::airdrop::CITY_AIRLIFTED;
                city.buildings[engine::upkeep::AIRPORT / 8] |= 1 << (engine::upkeep::AIRPORT % 8);
                let i = w.map.stored_index(city.x, city.y).unwrap();
                w.map.improvements[i] |= 0x02;
                w.cities.push(city);
            }
        });
    c.active = Some(trooper);
    c.moving = true;
    // Paradrop: a moved paratrooper gets PARADROPRULES1.
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            w.units[trooper.slot].moves_left = 0;
        });
    key(&mut c, "p");
    match &c.modal {
        Some(Modal::Notice { title, lines }) => {
            assert_eq!(*title, "Civ Rules: Paradrops");
            assert!(lines[0].contains("already moved"), "{lines:?}");
        }
        _ => panic!("the paradrop rules open: {}", c.status),
    }
    key(&mut c, "Escape");
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            w.units[trooper.slot].moves_left = w.movement_allowance(rules, 3, human, 0);
        });
    // An unmoved paratrooper picks a target; Escape cancels the pick.
    c.active = Some(trooper);
    key(&mut c, "p");
    assert_eq!(c.paradrop_pick, Some(trooper), "{}", c.status);
    key(&mut c, "Escape");
    assert!(c.paradrop_pick.is_none());
    // Airlift: the lift is listed, with the other airport only.
    c.active = Some(trooper);
    key(&mut c, "l");
    assert!(
        matches!(c.modal, Some(Modal::Airlift { .. })),
        "{}",
        c.status
    );
    assert_eq!(c.current_choices().len(), 1);
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    // An ocean target is explained and costs nothing.
    c.active = Some(trooper);
    key(&mut c, "p");
    let r = c.order(Command::Paradrop {
        unit: trooper,
        to: (cx + 2, cy + 4),
        sure: false,
    });
    assert!(r.is_err(), "{r:?}");
    assert!(
        matches!(&c.modal, Some(Modal::Notice { lines, .. }) if lines[0].contains("ocean")),
        "{}",
        c.status
    );
    key(&mut c, "Escape");
    // A land target in range: the drop happens.
    c.paradrop_pick = None;
    c.order(Command::Paradrop {
        unit: trooper,
        to: (cx + 4, cy),
        sure: false,
    })
    .unwrap();
    assert_eq!(unit_tile(&c, trooper), Some((cx + 4, cy)), "{}", c.status);
    // The dropped unit has used its turn: P is refused now.
    c.active = Some(trooper);
    key(&mut c, "p");
    assert!(matches!(c.modal, Some(Modal::Notice { .. })));
    key(&mut c, "Escape");
    // The other paratrooper is airlifted to the second airport: choose it
    // from the list, accept, read the Defense Minister's report.
    c.active = Some(lifted);
    key(&mut c, "l");
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    match &c.modal {
        Some(Modal::Notice { title, lines }) => {
            assert_eq!(*title, "Defense Minister");
            assert!(lines[0].contains("successful"), "{lines:?}");
        }
        _ => panic!("the airlift report opens: {}", c.status),
    }
    assert_eq!(unit_tile(&c, lifted), Some((cx + 2, cy)), "{}", c.status);
    key(&mut c, "Escape");
    // Both cities have airlifted: the unit may not be lifted again.
    c.active = Some(lifted);
    key(&mut c, "l");
    match &c.modal {
        Some(Modal::Notice { title, lines }) => {
            assert_eq!(*title, "Civ Rules: Airlifts");
            assert!(lines[0].contains("has already conducted"), "{lines:?}");
        }
        _ => panic!("the lift refusal opens: {}", c.status),
    }
}

/// #564, eighth slice: a Paradrop onto a city of a civ the player holds a
/// treaty with asks the incident question first, in both clients' shared
/// route; Proceed carries the answer in the order, an alliance is refused
/// with a notice, and the capture breaks the treaty (`engine::incident`).
#[test]
fn a_paradrop_on_a_city_under_treaty_asks_the_incident_question() {
    let f = Fixture::new();
    let path = f.rules_root().join("Rules.txt");
    let rules = fs::read_to_string(&path).unwrap().replace(
        "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
        "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000100000000",
    );
    fs::write(&path, rules).unwrap();
    let mut rules = tot_kit::parse_rules(&fs::read_to_string(&path).unwrap());
    let cosmic = rules.sections.get_mut("COSMIC").unwrap();
    cosmic.rows[19] = vec!["4".into()];
    cosmic.raw_lines[19] = "4 ; authored paradrop range".into();
    fs::write(&path, tot_kit::emit_rules(&rules)).unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let (centre, units) = sea_scene(
        &mut c,
        &[(0, 0), (4, 0)],
        &[(3, None, (0, 0), false), (3, None, (0, 0), false)],
    );
    let (trooper, spare, (cx, cy)) = (units[0], units[1], centre);
    let human = c.view().unwrap().observation.civ;
    let other = if human == 2 { 3 } else { 2 };
    let treaty = |c: &mut Client, word: u32| {
        c.loaded
            .as_mut()
            .unwrap()
            .session
            .edit_world_for_tests(move |w, _| {
                w.ai_state.alive_mask |= 1 << other;
                w.governments[usize::from(human)] = 1;
                w.diplomacy[usize::from(human)][other] = word | 1;
                w.diplomacy[other][usize::from(human)] = word | 1;
            });
    };
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let template = w.cities.iter().find(|c| c.city_id != 0).unwrap().clone();
            for (n, (dx, owner)) in [(0i32, human as u16), (4, other as u16)]
                .into_iter()
                .enumerate()
            {
                let mut city = template.clone();
                (city.x, city.y, city.owner) = ((i32::from(cx) + dx) as u16, cy, owner);
                city.original_owner = owner as _;
                city.city_id = w.cities.iter().map(|c| c.city_id).max().unwrap() + 1 + n as u32;
                let i = w.map.stored_index(city.x, city.y).unwrap();
                w.map.improvements[i] |= 0x02;
                w.cities.push(city);
            }
        });
    let target = (cx + 4, cy);
    // An alliance is refused with a notice, whatever the player says.
    treaty(&mut c, 8);
    c.active = Some(trooper);
    assert!(c.paradrop_to(trooper, target).is_err());
    assert!(
        matches!(&c.modal, Some(Modal::Notice { title, .. }) if *title == "Diplomatic incident"),
        "{}",
        c.status
    );
    key(&mut c, "Escape");
    assert_eq!(unit_tile(&c, trooper), Some((cx, cy)));
    // Peace: the question comes first, Escape drops nothing.
    treaty(&mut c, 4);
    c.paradrop_to(trooper, target).unwrap();
    assert!(
        matches!(
            &c.modal,
            Some(Modal::Confirm { command: Command::Paradrop { sure: true, .. }, label, .. })
                if label.contains("peace treaty")
        ),
        "{}",
        c.status
    );
    key(&mut c, "Escape");
    assert_eq!(unit_tile(&c, trooper), Some((cx, cy)), "nothing dropped");
    // Proceed drops, takes the empty city and breaks the peace.
    c.paradrop_to(trooper, target).unwrap();
    key(&mut c, "Enter");
    assert_eq!(unit_tile(&c, trooper), Some(target), "{}", c.status);
    let mut word = 0;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| word = w.diplomacy[usize::from(human)][other]);
    assert_eq!(word & 0xE, 0, "the peace is broken: {word:#x}");
    let _ = spare;
}

/// #561: Shift+P (Orders > Pillage) refuses a tile with nothing to destroy
/// with the original's CANTDO box, destroys the one thing a tile holds at once,
/// and asks what to destroy from two things up; near another civ's city under
/// treaty the incident question comes first and the pillage makes war.
#[test]
fn pillage_follows_the_original_menu_and_dialogs() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let (centre, units) = sea_scene(&mut c, &[(0, 0)], &[(3, None, (0, 0), false)]);
    let (soldier, (cx, cy)) = (units[0], centre);
    let human = c.view().unwrap().observation.civ;
    let other = if human == 2 { 3 } else { 2 };
    let set = |c: &mut Client, impr: u8| {
        c.loaded
            .as_mut()
            .unwrap()
            .session
            .edit_world_for_tests(move |w, _| {
                let i = w.map.stored_index(cx, cy).unwrap();
                (w.map.improvements[i], w.map.owner[i]) = (impr, 15);
            });
    };
    let tile = |c: &mut Client| {
        let mut impr = 0;
        c.loaded
            .as_mut()
            .unwrap()
            .session
            .edit_world_for_tests(|w, _| {
                impr = w.map.improvements[w.map.stored_index(cx, cy).unwrap()];
            });
        impr
    };
    // Nothing to destroy: the CANTDO box.
    set(&mut c, 0x01);
    c.active = Some(soldier);
    key(&mut c, "Shift+p");
    assert!(
        matches!(&c.modal, Some(Modal::Notice { title, lines })
            if *title == "Civ Rules: Orders" && lines[0].contains("cannot be performed")),
        "{}",
        c.status
    );
    key(&mut c, "Escape");
    // One thing: destroyed at once, whatever the picker would offer.
    set(&mut c, 0x11);
    c.active = Some(soldier);
    key(&mut c, "Shift+p");
    assert!(c.modal.is_none(), "{}", c.status);
    assert_eq!(tile(&mut c) & 0x10, 0, "the road is gone");
    // Two things: the menu, in the original's order; the pick decides.
    set(&mut c, 0x15);
    c.active = Some(soldier);
    key(&mut c, "Shift+p");
    assert!(
        matches!(&c.modal, Some(Modal::Pillage { .. })),
        "{}",
        c.status
    );
    let rows: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    assert_eq!(rows, ["Irrigation", "Road"]);
    key(&mut c, "Escape");
    assert_eq!(tile(&mut c), 0x15, "Escape destroys nothing");
    c.active = Some(soldier);
    key(&mut c, "Shift+p");
    c.choice = Some(0x10);
    key(&mut c, "Enter");
    assert_eq!(tile(&mut c), 0x05, "only the road went: {}", c.status);
    // Near another civ's city under peace, the incident question comes first.
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            w.ai_state.alive_mask |= 1 << other;
            w.governments[usize::from(human)] = 1;
            w.diplomacy[usize::from(human)][other] = 4;
            w.diplomacy[other][usize::from(human)] = 4;
            let mut city = w.cities.iter().find(|c| c.city_id != 0).unwrap().clone();
            (city.x, city.y, city.owner) = (cx + 2, cy, other as u16);
            city.original_owner = other as _;
            city.city_id = w.cities.iter().map(|c| c.city_id).max().unwrap() + 1;
            let i = w.map.stored_index(city.x, city.y).unwrap();
            w.map.improvements[i] |= 0x02;
            w.cities.push(city);
        });
    set(&mut c, 0x11);
    c.active = Some(soldier);
    key(&mut c, "Shift+p");
    assert!(
        matches!(
            &c.modal,
            Some(Modal::Confirm { command: Command::Pillage { sure: true, .. }, label, .. })
                if label.contains("peace treaty")
        ),
        "{}",
        c.status
    );
    key(&mut c, "Escape");
    assert_eq!(tile(&mut c), 0x11, "nothing destroyed");
    c.active = Some(soldier);
    key(&mut c, "Shift+p");
    key(&mut c, "Enter");
    assert_eq!(tile(&mut c) & 0x10, 0, "{}", c.status);
    let mut word = 0;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| word = w.diplomacy[usize::from(human)][other]);
    assert_eq!(word & 0xE, 0, "the peace is broken: {word:#x}");
    assert_ne!(word & 0x2000, 0, "and the civs are at war: {word:#x}");
}

/// #564: the Moving Units panel writes ` (N)` after `Moves:` for a unit whose
/// type has a range, as the original's redraw `0x533329` does (evidence
/// §Unit panel fuel): the whole moves it can still fly. The fixture's
/// unbuildable `Unit 3` becomes an aircraft of range 2 and one move.
#[test]
fn the_panel_shows_an_aircrafts_fuel() {
    let f = Fixture::new();
    let path = f.rules_root().join("Rules.txt");
    let rules = fs::read_to_string(&path).unwrap().replace(
        "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
        "Unit 3, nil, 1, 1., 2, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
    );
    fs::write(&path, rules).unwrap();
    let mut c = f.client();
    start(&mut c);
    let (_, units) = sea_scene(&mut c, &[(0, 0)], &[(3, None, (0, 0), false)]);
    let plane = units[0];
    c.stage_w = 1365.;
    let moves_line = |c: &Client| -> Option<String> {
        c.frame().draws.into_iter().find_map(|d| match d {
            Draw::Text { text, .. } if text.starts_with("No orders") => Some(text),
            _ => None,
        })
    };
    c.active = Some(plane);
    c.moving = true;
    assert_eq!(
        moves_line(&c).as_deref(),
        Some("No orders · fuel for 2 moves · no home city")
    );
    // One turn aloft: the second turn's worth is all that is left.
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| w.units[plane.slot].work = 1);
    c.refresh();
    assert_eq!(
        moves_line(&c).as_deref(),
        Some("No orders · fuel for 1 move · no home city")
    );
    // A land unit has no range and no figure.
    let land = c.view().unwrap().units[0];
    c.active = Some(land);
    c.refresh();
    let line = moves_line(&c).expect("a moves line");
    assert!(!line.contains("fuel"), "{line}");
}

/// #564 (go home, evidence §Go home): H outside a city sends the unit to the
/// nearest own city, not its home city; an aircraft out of fuel range for it
/// gets no order, as in the original, which says nothing.
#[test]
fn set_home_city_outside_a_city_goes_to_the_nearest_refuge() {
    let f = Fixture::new();
    let path = f.rules_root().join("Rules.txt");
    let rules = fs::read_to_string(&path).unwrap().replace(
        "Unit 3, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
        "Unit 3, nil, 1, 1., 30, 1a, 2d, 1h, 1f, 2, 0, 0, no, 000000000000000",
    );
    fs::write(&path, rules).unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let (_, units) = sea_scene(&mut c, &[], &[(3, None, (0, 0), false)]);
    let plane = units[0];
    c.active = Some(plane);
    c.moving = true;
    // The nearest city of the plane's civ, and the plane's orders.
    let mut nearest = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let me = w.units[plane.slot].owner;
            let here = (w.units[plane.slot].x, w.units[plane.slot].y);
            nearest = w
                .cities
                .iter()
                .filter(|c| c.city_id != 0 && (c.owner & 0x0F) as u8 == me)
                .map(|c| (w.air_distance(here, (c.x, c.y)), (c.x, c.y)))
                .min_by_key(|&(d, _)| d);
            // Far out of fuel range: the second turn aloft with one move left.
            w.units[plane.slot].work = 29;
        });
    let (distance, city) = nearest.expect("an own city");
    assert!(distance > 1, "{distance}");
    c.refresh();
    c.key("h").unwrap();
    assert_eq!(c.status, "no-refuge");
    let mut state = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            state = Some((w.units[plane.slot].orders, w.units[plane.slot].goto));
            // With fuel to spare the same command orders it there.
            w.units[plane.slot].work = 0;
        });
    assert_eq!(state, Some((engine::unit_orders::NONE, None)));
    c.refresh();
    c.key("h").unwrap();
    assert_eq!(c.status, "goto-set");
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            state = Some((w.units[plane.slot].orders, w.units[plane.slot].goto));
        });
    assert_eq!(state, Some((engine::goto::GOTO, Some(city))));
}

/// #623: G lists the cities the unit can go to, as `0x5493c7` does: the
/// owner's cities on its landmass first, "All Players" adds the known foreign
/// ones, and accepting one sends the unit there.
#[test]
fn g_lists_the_reachable_cities_and_goes_to_the_chosen_one() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let (centre, units) = sea_scene(
        &mut c,
        &[(0, 0), (2, 0), (4, 0), (6, 0)],
        &[(0, None, (0, 0), false)],
    );
    let (unit, (cx, cy)) = (units[0], centre);
    let human = c.view().unwrap().observation.civ;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let template = w.cities.iter().find(|c| c.city_id != 0).unwrap().clone();
            // The scene turned ocean into land without renumbering: one landmass.
            for dx in [0i32, 2, 4, 6] {
                let i = w.map.stored_index((i32::from(cx) + dx) as u16, cy).unwrap();
                w.map.landmass[i] = 250;
            }
            // Own cities at (2,0) and (6,0), a known foreign city at (4,0).
            for (n, (dx, owner)) in [(2i32, human), (6, human), (4, 5)].into_iter().enumerate() {
                let mut city = template.clone();
                (city.x, city.y, city.owner) = ((i32::from(cx) + dx) as u16, cy, owner as _);
                city.city_id = w.cities.iter().map(|c| c.city_id).max().unwrap() + 1 + n as u32;
                city.known_sizes = [0; 8];
                city.known_sizes[usize::from(human)] = 3;
                // The second own city has an Airport, the foreign one too (no marker).
                city.buildings = [0; 5];
                if n > 0 {
                    city.buildings[engine::airdrop::AIRPORT / 8] |=
                        1 << (engine::airdrop::AIRPORT % 8);
                }
                let i = w.map.stored_index(city.x, city.y).unwrap();
                w.map.improvements[i] |= 0x02;
                w.cities.push(city);
            }
        });
    c.active = Some(unit);
    key(&mut c, "g");
    assert!(matches!(c.modal, Some(Modal::GoTo { .. })), "{}", c.status);
    // Athena is on another landmass and the foreign city waits for All Players.
    assert_eq!(c.current_choices().len(), 2, "{:?}", c.current_choices());
    // The native item decoration: an own city's Airport (the unit is no Settlers).
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    assert!(
        !labels[0].contains('[') && labels[1].ends_with(" [Airport]"),
        "{labels:?}"
    );
    button(&mut c, "○ All Players");
    assert_eq!(c.current_choices().len(), 3, "{:?}", c.current_choices());
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    assert_eq!(
        labels.iter().filter(|l| l.contains("[Airport]")).count(),
        1,
        "a foreign city's Airport is not shown: {labels:?}"
    );
    button(&mut c, "● All Players");
    assert_eq!(c.current_choices().len(), 2);
    // Accept the second: the unit starts walking and leaves the rotation.
    key(&mut c, "ArrowDown");
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert_eq!(c.status, "goto-set");
    assert_eq!(unit_tile(&c, unit), Some((cx + 2, cy)), "one step at once");
    let orders = c
        .view()
        .unwrap()
        .observation
        .unit_orders
        .iter()
        .find(|&&(i, _)| i == unit.slot)
        .map(|&(_, o)| o);
    assert_eq!(orders, Some(engine::goto::GOTO));
    // Esc leaves the list without a command.
    c.active = Some(unit);
    key(&mut c, "g");
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
}

/// #566: a caravan stepping onto one of its own cities that builds a wonder meets
/// the Caravan Options menu (`0x54bf25`): Keep moving enters the city, Establish
/// trade route delivers and puts a route in the city, Help build wonder gives the
/// unit's shields to the wonder; both use the unit up.
#[test]
fn a_caravan_entering_its_own_wonder_city_meets_the_caravan_menu() {
    let f = Fixture::new();
    // The fixture rules have no Caravan: make unit type 25 one (role 7).
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    let row = "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 7, no,"),
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let human = c.view().unwrap().observation.civ;
    let (at, units) = sea_scene(
        &mut c,
        &[(0, 0), (2, 0)],
        &[
            (3, None, (0, 0), false),
            (3, None, (0, 0), false),
            (3, None, (0, 0), false),
        ],
    );
    let city_at = (at.0 + 2, at.1);
    let mut want = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let caravan = (0..64)
                .find(|&t| rules.unit_role(t) == Some(engine::caravan::ROLE_CARAVAN))
                .expect("the rules have a caravan");
            let own_home = w
                .cities
                .iter()
                .position(|c| c.city_id != 0 && c.owner == u16::from(human))
                .expect("the human has a city");
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, human);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("the human founds a city");
            w.units[slot].id = 0;
            let first_wonder = 0x28 + 2;
            w.cities[city].building = -(first_wonder as i8);
            w.cities[city].shield_box = 7;
            for unit in &units {
                let u = &mut w.units[unit.slot];
                u.type_id = caravan as u8;
                u.home = own_home as u16;
                u.moves_left = 3;
            }
            let rows = rules.cosmic_row(4).unwrap_or(10);
            want = Some((city, rules.unit_cost(caravan).unwrap() * rows));
        });
    let (city, added) = want.unwrap();
    c.refresh();
    // Keep moving: the unit simply enters the city.
    c.active = Some(units[0]);
    c.moving = true;
    key(&mut c, "6");
    let Some(Modal::Caravan { items, .. }) = &c.modal else {
        panic!(
            "a caravan menu was expected: {:?} {}",
            c.modal.is_some(),
            c.status
        );
    };
    assert_eq!(
        items,
        &[
            engine::caravan::KEEP_MOVING,
            engine::caravan::ESTABLISH_ROUTE,
            engine::caravan::HELP_WONDER
        ]
    );
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    assert_eq!(
        labels,
        ["Keep moving", "Establish trade route", "Help build wonder"]
    );
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert_eq!(
        unit_tile(&c, units[0]),
        Some(city_at),
        "kept moving into the city"
    );
    // Establish trade route with the second caravan.
    c.refresh();
    c.active = Some(units[1]);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        matches!(c.modal, Some(Modal::Caravan { .. })),
        "{}",
        c.status
    );
    key(&mut c, "ArrowDown");
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(c.status.starts_with("route-established "), "{}", c.status);
    assert!(
        c.feedback().starts_with("Trade route established"),
        "{}",
        c.feedback()
    );
    let mut routes = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            routes = Some((w.cities[city].route_count, w.units[units[1].slot].id));
        });
    assert_eq!(
        routes,
        Some((1, 0)),
        "a route in the city, the unit used up"
    );
    // Help build wonder with the third caravan.
    c.refresh();
    c.active = Some(units[2]);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        matches!(c.modal, Some(Modal::Caravan { .. })),
        "{}",
        c.status
    );
    key(&mut c, "ArrowDown");
    key(&mut c, "ArrowDown");
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(c.status.starts_with("wonder-helped "), "{}", c.status);
    assert!(
        c.feedback().starts_with("The caravan adds"),
        "{}",
        c.feedback()
    );
    let mut after = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            after = Some((w.cities[city].shield_box, w.units[units[2].slot].id));
        });
    assert_eq!(
        after,
        Some((7 + added as u16, 0)),
        "shields added, unit used up"
    );
}

/// #566: a caravan stepping onto a foreign city takes the trade route at once
/// (`0x54bf25`'s flag, asked before the attack): no menu, no attack
/// confirmation, the defender untouched and the unit used up.
#[test]
fn a_caravan_stepping_onto_a_foreign_city_establishes_the_route() {
    let f = Fixture::new();
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    let row = "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 7, no,"),
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let human = c.view().unwrap().observation.civ;
    let (at, units) = sea_scene(&mut c, &[(0, 0), (2, 0)], &[(3, None, (0, 0), false)]);
    let city_at = (at.0 + 2, at.1);
    let mut placed = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let caravan = (0..64)
                .find(|&t| rules.unit_role(t) == Some(engine::caravan::ROLE_CARAVAN))
                .expect("the rules have a caravan");
            let own_home = w
                .cities
                .iter()
                .position(|c| c.city_id != 0 && c.owner == u16::from(human))
                .expect("the human has a city");
            let other = (1..8u8).find(|&k| k != human).unwrap();
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, human);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("a city is founded");
            // The city and the settler, now its defender, go to another civ.
            w.cities[city].owner = u16::from(other);
            (w.units[slot].owner, w.units[slot].type_id) = (other, 1);
            let u = &mut w.units[units[0].slot];
            u.type_id = caravan as u8;
            u.home = own_home as u16;
            u.moves_left = 3;
            placed = Some((city, slot, w.units[slot].id, own_home));
        });
    let (city, defender, defender_id, home) = placed.unwrap();
    c.refresh();
    c.active = Some(units[0]);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        c.modal.is_none(),
        "no menu and no confirmation: {}",
        c.status
    );
    assert!(c.status.starts_with("route-established "), "{}", c.status);
    assert!(
        c.feedback().starts_with("Trade route established"),
        "{}",
        c.feedback()
    );
    let mut after = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            after = Some((
                w.units[units[0].slot].id,
                w.units[defender].id,
                w.cities[home].route_partners.contains(&(city as i16)),
            ));
        });
    assert_eq!(
        after,
        Some((0, defender_id, true)),
        "the unit used up, the defender untouched, the route in the home city"
    );
    // The home city's Info pane lists it, with three letters of the partner's name.
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| w.cities[city].name = "Xanadu".into());
    c.refresh();
    key(&mut c, "Escape");
    open_city(&mut c);
    assert_eq!(c.city.unwrap().slot, home);
    let before = c.checkpoint().unwrap();
    let rows: Vec<String> = texts_of(&c)
        .into_iter()
        .filter(|t| t.starts_with("Xan "))
        .collect();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].contains(": "), "{rows:?}");
    assert!(!texts_of(&c).iter().any(|t| t.contains("Xanadu")));
    assert_eq!(
        before,
        c.checkpoint().unwrap(),
        "inspecting changes nothing"
    );
}

/// #566: a Diplomat stepping onto a foreign city meets the Spy Options menu
/// (`0x4a53ab`) instead of an attack confirmation; Establish Embassy marks the
/// embassy and contact and uses the Diplomat up.
#[test]
fn a_diplomat_stepping_onto_a_foreign_city_meets_the_spy_options_menu() {
    let f = Fixture::new();
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    let row = "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 6, no,"),
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let human = c.view().unwrap().observation.civ;
    let (at, units) = sea_scene(&mut c, &[(0, 0), (2, 0)], &[(3, None, (0, 0), false)]);
    let city_at = (at.0 + 2, at.1);
    let mut placed = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let diplomat = (0..64)
                .find(|&t| rules.unit_role(t) == Some(engine::diplomat::ROLE_DIPLOMAT))
                .expect("the rules have a diplomat");
            let other = (1..8u8).find(|&k| k != human).unwrap();
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, human);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("a city is founded");
            w.cities[city].owner = u16::from(other);
            (w.units[slot].owner, w.units[slot].type_id) = (other, 1);
            w.diplomacy[usize::from(human)][usize::from(other)] = 0;
            w.diplomacy[usize::from(other)][usize::from(human)] = 0;
            let u = &mut w.units[units[0].slot];
            u.type_id = diplomat as u8;
            u.moves_left = 3;
            placed = Some((other, slot, w.units[slot].id));
        });
    let (other, defender, defender_id) = placed.unwrap();
    c.refresh();
    c.active = Some(units[0]);
    c.moving = true;
    key(&mut c, "6");
    let Some(Modal::Diplomat { items, greyed, .. }) = &c.modal else {
        panic!("the Spy Options menu was expected: {}", c.status);
    };
    assert_eq!(items[..2], [0, 1], "{items:?}");
    assert!(greyed.is_empty() || greyed == &[engine::diplomat::INCITE_REVOLT]);
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    assert_eq!(labels[..2], ["Establish Embassy", "Investigate City"]);
    // The menu's first row is Establish Embassy.
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(c.status.starts_with("mission-done 0 1"), "{}", c.status);
    assert!(
        c.feedback().starts_with("Embassy established"),
        "{}",
        c.feedback()
    );
    let mut after = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            after = Some((
                w.units[units[0].slot].id,
                w.units[defender].id,
                w.diplomacy[usize::from(human)][usize::from(other)] & 0x81,
                w.diplomacy[usize::from(other)][usize::from(human)] & 0x81,
            ));
        });
    assert_eq!(
        after,
        Some((0, defender_id, 0x81, 0x01)),
        "the Diplomat used up, no battle, the embassy one way and contact both ways"
    );
}

/// #566: Steal Technology from the Spy Options menu asks the INCIDENT question under a
/// treaty (`0x4a4c7f`), then steals a technology the victim has and the Diplomat's civ lacks;
/// the Diplomat is used up.
#[test]
fn steal_technology_asks_the_incident_question_and_steals() {
    let f = Fixture::new();
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    let row = "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 6, no,"),
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let human = c.view().unwrap().observation.civ;
    let (at, units) = sea_scene(&mut c, &[(0, 0), (2, 0)], &[(3, None, (0, 0), false)]);
    let city_at = (at.0 + 2, at.1);
    let mut placed = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let diplomat = (0..64)
                .find(|&t| rules.unit_role(t) == Some(engine::diplomat::ROLE_DIPLOMAT))
                .expect("the rules have a diplomat");
            let other = (1..8u8).find(|&k| k != human).unwrap();
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, human);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("a city is founded");
            w.cities[city].owner = u16::from(other);
            (w.units[slot].owner, w.units[slot].type_id) = (other, 1);
            // A cease-fire: the INCIDENT question is asked.
            w.diplomacy[usize::from(human)][usize::from(other)] = 0x02;
            w.diplomacy[usize::from(other)][usize::from(human)] = 0x02;
            w.techs[usize::from(human)] = [0; 32];
            w.techs[usize::from(other)] = [0xff; 32];
            let u = &mut w.units[units[0].slot];
            u.type_id = diplomat as u8;
            u.moves_left = 3;
            placed = Some(other);
        });
    let other = placed.unwrap();
    c.refresh();
    c.active = Some(units[0]);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        matches!(c.modal, Some(Modal::Diplomat { .. })),
        "{}",
        c.status
    );
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    let steal = labels
        .iter()
        .position(|l| l == "Steal Technology")
        .expect("the menu offers Steal Technology");
    for _ in 0..=steal {
        key(&mut c, "ArrowDown");
    }
    key(&mut c, "Enter");
    let Some(Modal::Confirm { label, .. }) = &c.modal else {
        panic!("the incident question was expected: {}", c.status);
    };
    assert!(label.contains("international incident"), "{label}");
    key(&mut c, "Enter");
    // A stolen technology may leave the research chooser required.
    assert!(
        c.modal.is_none() || matches!(c.modal, Some(Modal::Research)),
        "{}",
        c.status
    );
    assert!(
        c.status.starts_with("mission-done 2 1 stolen "),
        "{}",
        c.status
    );
    assert!(c.feedback().starts_with("We stole "), "{}", c.feedback());
    let mut after = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            after = Some((
                w.units[units[0].slot].id,
                w.techs[usize::from(human)]
                    .iter()
                    .map(|b| b.count_ones())
                    .sum::<u32>(),
            ));
        });
    let (id, known) = after.unwrap();
    assert_eq!(
        (id, known),
        (0, 1),
        "the Diplomat is used up; one technology stolen from civ {other}"
    );
}

/// #566: Industrial Sabotage from the Spy Options menu asks the INCIDENT question under a
/// treaty (`0x4a4c7f`), then destroys the city's only improvement (the shield box is empty,
/// so the production roll is not drawn); the Diplomat is used up.
#[test]
fn industrial_sabotage_asks_the_incident_question_and_destroys_an_improvement() {
    let f = Fixture::new();
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    let row = "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 6, no,"),
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let human = c.view().unwrap().observation.civ;
    let (at, units) = sea_scene(&mut c, &[(0, 0), (2, 0)], &[(3, None, (0, 0), false)]);
    let city_at = (at.0 + 2, at.1);
    let mut placed = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let diplomat = (0..64)
                .find(|&t| rules.unit_role(t) == Some(engine::diplomat::ROLE_DIPLOMAT))
                .expect("the rules have a diplomat");
            let other = (1..8u8).find(|&k| k != human).unwrap();
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, human);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("a city is founded");
            w.cities[city].owner = u16::from(other);
            (w.units[slot].owner, w.units[slot].type_id) = (other, 1);
            // A cease-fire: the INCIDENT question is asked.
            w.diplomacy[usize::from(human)][usize::from(other)] = 0x02;
            w.diplomacy[usize::from(other)][usize::from(human)] = 0x02;
            w.cities[city].buildings = [0b0000_0100, 0, 0, 0, 0];
            w.cities[city].shield_box = 0;
            let u = &mut w.units[units[0].slot];
            u.type_id = diplomat as u8;
            u.moves_left = 3;
            placed = Some((other, city));
        });
    let (other, city) = placed.unwrap();
    c.refresh();
    c.active = Some(units[0]);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        matches!(c.modal, Some(Modal::Diplomat { .. })),
        "{}",
        c.status
    );
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    let steal = labels
        .iter()
        .position(|l| l == "Industrial Sabotage")
        .expect("the menu offers Industrial Sabotage");
    for _ in 0..=steal {
        key(&mut c, "ArrowDown");
    }
    key(&mut c, "Enter");
    let Some(Modal::Confirm { label, .. }) = &c.modal else {
        panic!("the incident question was expected: {}", c.status);
    };
    assert!(label.contains("international incident"), "{label}");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(
        c.status.starts_with("mission-done 3 1 sabotaged 2 0"),
        "{}",
        c.status
    );
    assert!(c.feedback().contains("is destroyed"), "{}", c.feedback());
    let mut after = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            after = Some((w.units[units[0].slot].id, w.cities[city].buildings));
        });
    let (id, buildings) = after.unwrap();
    assert_eq!(
        (id, buildings),
        (0, [0; 5]),
        "the Diplomat is used up and the improvement of civ {other}'s city destroyed"
    );
}

#[test]
fn poison_water_asks_the_incident_question_and_shrinks_the_city() {
    let f = Fixture::new();
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    // The Spy (type 47) is a role-6 unit here, as in the original rules.
    let row = "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 6, no,"),
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let human = c.view().unwrap().observation.civ;
    let (at, units) = sea_scene(&mut c, &[(0, 0), (2, 0)], &[(3, None, (0, 0), false)]);
    let city_at = (at.0 + 2, at.1);
    let mut placed = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let spy = engine::diplomat::SPY_TYPE;
            assert_eq!(
                rules.unit_role(usize::from(spy)),
                Some(engine::diplomat::ROLE_DIPLOMAT)
            );
            let other = (1..8u8).find(|&k| k != human).unwrap();
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, human);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("a city is founded");
            w.cities[city].owner = u16::from(other);
            (w.units[slot].owner, w.units[slot].type_id) = (other, 1);
            // A cease-fire: the INCIDENT question is asked.
            w.diplomacy[usize::from(human)][usize::from(other)] = 0x02;
            w.diplomacy[usize::from(other)][usize::from(human)] = 0x02;
            w.cities[city].size = 3;
            let u = &mut w.units[units[0].slot];
            u.type_id = spy;
            u.moves_left = 3;
            placed = Some((other, city));
        });
    let (other, city) = placed.unwrap();
    c.refresh();
    c.active = Some(units[0]);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        matches!(c.modal, Some(Modal::Diplomat { .. })),
        "{}",
        c.status
    );
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    let steal = labels
        .iter()
        .position(|l| l == "Poison Water Supply")
        .expect("the menu offers Poison Water Supply");
    for _ in 0..=steal {
        key(&mut c, "ArrowDown");
    }
    key(&mut c, "Enter");
    let Some(Modal::Confirm { label, .. }) = &c.modal else {
        panic!("the incident question was expected: {}", c.status);
    };
    assert!(label.contains("international incident"), "{label}");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(c.status.starts_with("mission-done 4 "), "{}", c.status);
    assert!(c.feedback().contains("poisoned"), "{}", c.feedback());
    let mut after = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            after = Some(w.cities[city].size);
        });
    assert_eq!(
        after,
        Some(2),
        "the water of civ {other}'s city is poisoned: size 3 shrinks to 2"
    );
}

#[test]
fn plant_nuclear_asks_the_yes_no_question_and_ends_in_a_blast_or_a_capture() {
    let f = Fixture::new();
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    // The Spy (type 47) is a role-6 unit here, as in the original rules.
    let row = "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 6, no,"),
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let human = c.view().unwrap().observation.civ;
    let (at, units) = sea_scene(&mut c, &[(0, 0), (2, 0)], &[(3, None, (0, 0), false)]);
    let city_at = (at.0 + 2, at.1);
    let mut placed = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let spy = engine::diplomat::SPY_TYPE;
            assert_eq!(
                rules.unit_role(usize::from(spy)),
                Some(engine::diplomat::ROLE_DIPLOMAT)
            );
            let other = (1..8u8).find(|&k| k != human).unwrap();
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, human);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("a city is founded");
            w.cities[city].owner = u16::from(other);
            (w.units[slot].owner, w.units[slot].type_id) = (other, 1);
            // A cease-fire: the INCIDENT question is asked.
            w.diplomacy[usize::from(human)][usize::from(other)] = 0x02;
            w.diplomacy[usize::from(other)][usize::from(human)] = 0x02;
            w.cities[city].size = 3;
            // The menu item needs Rocketry (0x49), Nuclear Fission (0x3a) and a built Manhattan
            // Project (wonder 23, never obsolete in this rules file).
            for tech in [0x49usize, 0x3a] {
                w.techs[usize::from(human)][tech / 8] |= 1 << (tech % 8);
            }
            w.wonders[23] = city as i16;
            let u = &mut w.units[units[0].slot];
            u.type_id = spy;
            u.moves_left = 3;
            placed = Some((other, city));
        });
    let (other, city) = placed.unwrap();
    // The wonder put there by hand is no news.
    c.great = Default::default();
    c.refresh();
    c.active = Some(units[0]);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        matches!(c.modal, Some(Modal::Diplomat { .. })),
        "{}",
        c.status
    );
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    let steal = labels
        .iter()
        .position(|l| l == "Plant Nuclear Device")
        .expect("the menu offers Plant Nuclear Device");
    for _ in 0..=steal {
        key(&mut c, "ArrowDown");
    }
    key(&mut c, "Enter");
    let Some(Modal::Confirm { label, .. }) = &c.modal else {
        panic!("the incident question was expected: {}", c.status);
    };
    assert!(label.contains("nuclear device"), "{label}");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(c.status.starts_with("mission-done 5 "), "{}", c.status);
    // The escape pre-checks may catch the Spy (about 70 percent of the time); otherwise the blast
    // halves the city, whichever way the shared random draws fall.
    let feedback = c.feedback();
    let mut after = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            after = Some(w.cities[city].size);
        });
    if feedback.contains("device detonates") {
        assert_eq!(after, Some(2), "civ {other}'s city of size 3 is halved");
    } else {
        assert!(feedback.contains("caught"), "{feedback}");
        assert_eq!(after, Some(3));
    }
}

#[test]
fn a_spy_steals_the_technology_it_picks_from_the_list() {
    let f = Fixture::new();
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    let row = "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 6, no,"),
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let human = c.view().unwrap().observation.civ;
    let (at, units) = sea_scene(&mut c, &[(0, 0), (2, 0)], &[(3, None, (0, 0), false)]);
    let city_at = (at.0 + 2, at.1);
    let mut placed = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let other = (1..8u8).find(|&k| k != human).unwrap();
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, human);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("a city is founded");
            w.cities[city].owner = u16::from(other);
            (w.units[slot].owner, w.units[slot].type_id) = (other, 1);
            // No treaty: no INCIDENT question. The city's civ knows advances 3 and 5, ours none.
            w.diplomacy[usize::from(human)][usize::from(other)] = 0;
            w.diplomacy[usize::from(other)][usize::from(human)] = 0;
            w.cities[city].flags &= !engine::diplomat::CITY_STOLEN;
            w.techs[usize::from(human)] = [0; 32];
            w.techs[usize::from(other)] = [0; 32];
            for tech in [3usize, 5] {
                w.techs[usize::from(other)][tech / 8] |= 1 << (tech % 8);
            }
            let u = &mut w.units[units[0].slot];
            u.type_id = engine::diplomat::SPY_TYPE;
            u.moves_left = 3;
            placed = Some(city);
        });
    placed.unwrap();
    c.refresh();
    c.active = Some(units[0]);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        matches!(c.modal, Some(Modal::Diplomat { .. })),
        "{}",
        c.status
    );
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    let steal = labels
        .iter()
        .position(|l| l == "Steal Technology")
        .expect("the menu offers Steal Technology");
    for _ in 0..=steal {
        key(&mut c, "ArrowDown");
    }
    key(&mut c, "Enter");
    let Some(Modal::StealList { items, .. }) = &c.modal else {
        panic!("the technology list was expected: {}", c.status);
    };
    assert_eq!(
        items,
        &vec![3u8, 5],
        "the rows the city's civ knows and we lack"
    );
    let names: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    assert_eq!(names.len(), 2);
    // The second row.
    key(&mut c, "ArrowDown");
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(c.status.starts_with("mission-done 2 "), "{}", c.status);
    let feedback = c.feedback();
    if c.status.contains(" stolen ") {
        assert!(feedback.contains(&names[1]), "{feedback}");
        let mut knows = false;
        c.loaded
            .as_mut()
            .unwrap()
            .session
            .edit_world_for_tests(|w, _| {
                knows = w.techs[usize::from(human)][0] & (1 << 5) != 0;
                assert_eq!(
                    w.techs[usize::from(human)][0] & (1 << 3),
                    0,
                    "only the pick"
                );
            });
        assert!(knows);
    } else {
        assert!(feedback.contains("caught"), "{feedback}");
    }
}

/// The improvements list says what Coastal Fortress, SAM Missile Battery and SDI Defense do in a battle (#815),
/// beside the Sell button, and says nothing in the city of record 0, where the original's battle ignores them.
#[test]
fn the_improvements_list_says_what_a_defensive_building_does() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    open_city(&mut c);
    let human = c.view().unwrap().observation.civ;
    let mut second = 0;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let first = w.cities.iter().position(|k| k.city_id != 0).unwrap();
            assert_eq!(first, 0, "the first city founded has record 0");
            for id in [17usize, 27, 28] {
                w.cities[0].buildings[id >> 3] |= 1 << (id & 7);
            }
            let mut other = w.cities[0].clone();
            other.city_id = w.cities.iter().map(|k| k.city_id).max().unwrap() + 1;
            (other.x, other.owner) = (other.x + 4, u16::from(human));
            w.cities.push(other);
            second = w.cities.len() - 1;
        });
    c.refresh();
    let said = |c: &Client| -> Vec<String> {
        texts_of(c)
            .into_iter()
            .filter(|t| t.starts_with("2x vs "))
            .collect()
    };
    c.city_panel = CityPanel::Improvements;
    assert!(texts_of(&c).iter().any(|t| t.starts_with("Upkeep: ")));
    assert!(said(&c).is_empty(), "{:?}", said(&c));
    let view = c.view().unwrap();
    let info = view.city_info.iter().find(|d| d.index == second).unwrap();
    c.city = Some(Entity {
        slot: second,
        id: info.city_id,
    });
    let mut words = said(&c);
    words.sort();
    assert_eq!(words, ["2x vs aircraft", "2x vs missiles", "2x vs ships"]);
    // Nothing runs under a Sell button, which starts 74 pixels from the pane's right edge.
    let (x, _, w, _) = super::city::INFO_PANE;
    for d in c.frame().draws {
        if let Draw::Text { x: at, text, .. } = d {
            if text.starts_with("2x vs ") {
                assert!(at + text.len() as f64 * 7. <= x + w - 74., "{text} at {at}");
            }
        }
    }
}

#[test]
fn a_spy_sabotages_the_improvement_it_picks_from_the_list() {
    let f = Fixture::new();
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    let row = "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 6, no,"),
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let human = c.view().unwrap().observation.civ;
    let (at, units) = sea_scene(&mut c, &[(0, 0), (2, 0)], &[(3, None, (0, 0), false)]);
    let city_at = (at.0 + 2, at.1);
    let mut placed = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let other = (1..8u8).find(|&k| k != human).unwrap();
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, human);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("a city is founded");
            w.cities[city].owner = u16::from(other);
            (w.units[slot].owner, w.units[slot].type_id) = (other, 1);
            // No treaty: no INCIDENT question. The city's civ knows advances 3 and 5, ours none.
            w.diplomacy[usize::from(human)][usize::from(other)] = 0;
            w.diplomacy[usize::from(other)][usize::from(human)] = 0;
            w.cities[city].flags &= !engine::diplomat::CITY_STOLEN;
            for id in [3usize, 5] {
                w.cities[city].buildings[id >> 3] |= 1 << (id & 7);
            }
            let u = &mut w.units[units[0].slot];
            u.type_id = engine::diplomat::SPY_TYPE;
            u.moves_left = 3;
            placed = Some(city);
        });
    placed.unwrap();
    c.refresh();
    c.active = Some(units[0]);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        matches!(c.modal, Some(Modal::Diplomat { .. })),
        "{}",
        c.status
    );
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    let steal = labels
        .iter()
        .position(|l| l == "Industrial Sabotage")
        .expect("the menu offers Industrial Sabotage");
    for _ in 0..=steal {
        key(&mut c, "ArrowDown");
    }
    key(&mut c, "Enter");
    let Some(Modal::SabotageList { items, .. }) = &c.modal else {
        panic!("the improvement list was expected: {}", c.status);
    };
    assert_eq!(
        items,
        &vec![3u8, 5, 0],
        "the city's improvements, then the production"
    );
    let names: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    assert_eq!(names.len(), 3);
    assert_eq!(names[2], "Production");
    // The second row.
    key(&mut c, "ArrowDown");
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(c.status.starts_with("mission-done 3 "), "{}", c.status);
    assert!(
        c.status.contains(" sabotaged 5 ") || c.status.contains("caught"),
        "only the pick: {}",
        c.status
    );
    let feedback = c.feedback();
    assert!(
        feedback.contains("caught") || feedback.contains(&names[1]),
        "{feedback}"
    );
}

#[test]
fn incite_a_revolt_shows_the_price_and_changes_the_city_s_owner() {
    let f = Fixture::new();
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    let row = "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 6, no,"),
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let human = c.view().unwrap().observation.civ;
    let (at, units) = sea_scene(&mut c, &[(0, 0), (2, 0)], &[(3, None, (0, 0), false)]);
    let city_at = (at.0 + 2, at.1);
    let mut placed = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let spy = engine::diplomat::SPY_TYPE;
            let other = (1..8u8).find(|&k| k != human).unwrap();
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, human);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("a city is founded");
            w.cities[city].owner = u16::from(other);
            (w.units[slot].owner, w.units[slot].type_id) = (other, 1);
            w.diplomacy[usize::from(human)][usize::from(other)] = 0;
            w.diplomacy[usize::from(other)][usize::from(human)] = 0;
            w.cities[city].size = 3;
            // The victim's capital, far from the Spy.
            let mut capital = w.cities[city].clone();
            capital.city_id += 1000;
            capital.x += 12;
            capital.buildings[0] |= 1 << 1;
            capital.name = "Capital".into();
            w.cities.push(capital);
            w.treasury[usize::from(human)] = 20000;
            w.treasury[usize::from(other)] = 300;
            w.governments[usize::from(other)] = 2;
            let u = &mut w.units[units[0].slot];
            u.type_id = spy;
            u.moves_left = 3;
            placed = Some((other, city));
        });
    let (other, city) = placed.unwrap();
    c.refresh();
    c.active = Some(units[0]);
    c.moving = true;
    key(&mut c, "6");
    assert!(
        matches!(c.modal, Some(Modal::Diplomat { .. })),
        "{}",
        c.status
    );
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    let incite = labels
        .iter()
        .position(|l| l == "Incite a Revolt")
        .expect("the menu offers Incite a Revolt");
    for _ in 0..=incite {
        key(&mut c, "ArrowDown");
    }
    key(&mut c, "Enter");
    let Some(Modal::Incite { price, twice, .. }) = &c.modal else {
        panic!("the price menu was expected: {}", c.status);
    };
    let (price, twice) = (*price, *twice);
    assert!(price > 0 && !twice, "{price} {twice}");
    let labels: Vec<String> = c.current_choices().into_iter().map(|(_, l)| l).collect();
    assert_eq!(labels, [format!("Incite a revolt for {price} gold")]);
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(c.status.starts_with("mission-done 6 "), "{}", c.status);
    assert!(great_lines(&c)[0].contains(" is ours. "), "{}", c.status);
    let status = c.status.clone();
    c.modal = None;
    c.status = status;
    assert!(c.feedback().contains("revolts"), "{}", c.feedback());
    let mut after = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            after = Some((w.cities[city].owner, w.treasury[usize::from(human)]));
        });
    let (owner, gold) = after.unwrap();
    assert_eq!(
        owner,
        u16::from(human),
        "civ {other}'s city joins us for the price shown"
    );
    // The price is paid; the capture dispatcher then gives the thief its loot from the victim.
    assert!(gold >= 20000 - price, "{gold} {price}");
    assert!(gold < 20000 - price + 20000, "{gold} {price}");
}

/// #883: a Spy beside a lone foreign unit in the open is asked what to do; the bribe names its price, is
/// paid only when chosen, and the Spy steps onto the tile. Sabotage hurts the unit. With too little gold
/// the price is told and nothing is offered; a stack or a Democracy's unit cannot be bought.
#[test]
fn a_spy_bribes_or_sabotages_a_unit_in_the_open() {
    let f = Fixture::new();
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    let row = "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 47, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 6, no,"),
    )
    .unwrap();
    for part in ["pay", "sabotage", "poor", "stack", "democracy"] {
        let mut c = f.client();
        start(&mut c);
        founding(&mut c);
        let human = usize::from(c.view().unwrap().observation.civ);
        let (_, units) = sea_scene(
            &mut c,
            &[(0, 0), (2, 0)],
            &[(3, None, (0, 0), false), (3, None, (2, 0), false)],
        );
        let (spy, target) = (units[0].slot, units[1].slot);
        let other = if human == 1 { 2 } else { 1 };
        let mut world = |edit: &mut dyn FnMut(&mut engine::WorldState)| {
            let session = &mut c.loaded.as_mut().unwrap().session;
            session.edit_world_for_tests(|w, _| edit(w));
            c.refresh();
        };
        world(&mut |w| {
            (w.units[spy].type_id, w.units[spy].moves_left) = (engine::diplomat::SPY_TYPE, 3);
            (w.units[target].owner, w.units[target].damage) = (other as u8, 0);
            w.game_flags |= engine::combat::GAME_FLAG_PERSISTENT_DAMAGE;
            w.treasury[human] = if part == "poor" { 0 } else { 5000 };
            w.treasury[other] = 300;
            w.governments[other] = if part == "democracy" { 6 } else { 2 };
            if part == "stack" {
                let mut second = w.units[target].clone();
                second.id += 5000;
                w.units.push(second);
            }
        });
        c.active = Some(units[0]);
        c.moving = true;
        key(&mut c, "6");
        if part == "stack" {
            assert!(
                c.modal.is_none() && c.status.contains("alone"),
                "{}",
                c.status
            );
            continue;
        }
        let rows = |c: &Client| -> Vec<String> {
            c.current_choices().into_iter().map(|(_, l)| l).collect()
        };
        assert_eq!(
            rows(&c),
            ["Bribe Unit", "Sabotage Unit"],
            "{part}: {}",
            c.status
        );
        key(&mut c, "ArrowDown");
        if part == "sabotage" {
            key(&mut c, "ArrowDown");
        }
        key(&mut c, "Enter");
        if part == "sabotage" {
            assert!(c.status.starts_with("unit-sabotaged 3 "), "{}", c.status);
            assert!(c.feedback().contains("sabotaged"), "{}", c.feedback());
        } else if part == "pay" {
            let Some(Modal::Bribe { price, .. }) = &c.modal else {
                panic!("the price was expected: {}", c.status);
            };
            let price = *price;
            assert_eq!(
                rows(&c),
                ["Forget it.".into(), format!("Pay {price} gold.")]
            );
            // Forgotten first, then asked again and paid.
            key(&mut c, "ArrowDown");
            key(&mut c, "Enter");
            assert!(
                c.modal.is_none() && c.status.contains("No bribe"),
                "{}",
                c.status
            );
            for answer in [1, 2] {
                if answer == 1 {
                    key(&mut c, "6");
                }
                for _ in 0..answer {
                    key(&mut c, "ArrowDown");
                }
                key(&mut c, "Enter");
            }
            assert_eq!(c.status, format!("bribed 3 {price} 1"));
            assert!(c.feedback().contains("joins us"), "{}", c.feedback());
        } else {
            let Some(Modal::Notice { lines, .. }) = &c.modal else {
                panic!("a box was expected: {}", c.status);
            };
            let word = if part == "poor" {
                "desert for"
            } else {
                "Democracy"
            };
            assert!(lines[0].contains(word), "{lines:?}");
        }
        let (spy_id, target_id) = (units[0].id, units[1].id);
        let mut checked = false;
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_world_for_tests(|w, _| {
            let t = w.units[target].clone();
            assert_eq!(t.id, target_id);
            assert_eq!(
                usize::from(t.owner),
                if part == "pay" { human } else { other }
            );
            assert_eq!(t.damage, if part == "sabotage" { 5 } else { 0 });
            let beside =
                w.units[spy].id == spy_id && (w.units[spy].x, w.units[spy].y) == (t.x, t.y);
            assert_eq!(
                beside,
                part == "pay",
                "the Spy steps onto the bought unit's tile"
            );
            checked = true;
        });
        assert!(checked);
    }
}

/// #566: a caravan's Go To stops before its destination city and asks the
/// Caravan Options menu there (the move routine asks it on every step); Help
/// build wonder then uses the unit up.
#[test]
fn a_caravan_go_to_meets_the_caravan_menu_at_its_destination() {
    let f = Fixture::new();
    let rules_path = f.rules_root().join("Rules.txt");
    let text = fs::read_to_string(&rules_path).unwrap();
    let row = "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 0, no,";
    assert!(text.contains(row));
    fs::write(
        &rules_path,
        text.replace(row, "Unit 25, nil, 0, 1., 0, 1a, 2d, 1h, 1f, 2, 0, 7, no,"),
    )
    .unwrap();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let human = c.view().unwrap().observation.civ;
    let (at, units) = sea_scene(
        &mut c,
        &[(0, 0), (2, 0)],
        &[(3, None, (0, 0), false), (3, None, (0, 0), false)],
    );
    let city_at = (at.0 + 2, at.1);
    let mut want = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let caravan = (0..64)
                .find(|&t| rules.unit_role(t) == Some(engine::caravan::ROLE_CARAVAN))
                .expect("the rules have a caravan");
            let own_home = w
                .cities
                .iter()
                .position(|c| c.city_id != 0 && c.owner == u16::from(human))
                .expect("the human has a city");
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, human);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("the human founds a city");
            w.units[slot].id = 0;
            w.cities[city].building = -(0x28 + 2);
            let u = &mut w.units[units[0].slot];
            u.type_id = caravan as u8;
            u.home = own_home as u16;
            u.moves_left = 3;
            want = Some(city);
        });
    let city = want.unwrap();
    c.refresh();
    c.active = Some(units[1]);
    c.moving = true;
    c.order(Command::GoTo {
        unit: units[0],
        to: city_at,
    })
    .unwrap();
    let Some(Modal::Caravan { items, to, .. }) = &c.modal else {
        panic!("a caravan menu was expected: {}", c.status);
    };
    assert_eq!(*to, city_at);
    assert_eq!(
        items,
        &[
            engine::caravan::KEEP_MOVING,
            engine::caravan::ESTABLISH_ROUTE,
            engine::caravan::HELP_WONDER
        ]
    );
    assert_eq!(unit_tile(&c, units[0]), Some(at), "stopped at the gate");
    assert_eq!(c.active, Some(units[0]));
    key(&mut c, "ArrowDown");
    key(&mut c, "ArrowDown");
    key(&mut c, "ArrowDown");
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(c.status.starts_with("wonder-helped "), "{}", c.status);
    let mut gone = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            gone = Some(w.units[units[0].slot].id == 0 && w.cities[city].city_id != 0)
        });
    assert_eq!(gone, Some(true), "the unit is used up");
}

#[test]
fn goto_rows_show_the_pollution_count_and_the_airport() {
    use engine::goto_list::CityMarks;
    let none = CityMarks::default();
    assert_eq!(goto_label("Roma", none), "Roma");
    let marks = CityMarks {
        polluted: 3,
        airport: true,
    };
    assert_eq!(goto_label("Roma", marks), "Roma (3 polluted) [Airport]");
}

#[test]
fn roads_connect_to_neighbouring_roads_and_cities_with_the_original_pieces() {
    use engine::player::TileView;
    let road = TileView {
        terrain: 2,
        river: false,
        special: false,
        road: true,
        rail: false,
    };
    let rail = TileView { rail: true, ..road };
    let none = TileView {
        road: false,
        ..road
    };
    // A 10-column (w2 = 20), 6-row world; stored tile (x, y) is at index
    // y * 10 + x / 2.
    let mut seen: Vec<Option<TileView>> = vec![None; 60];
    for y in 0..6 {
        for x in (y % 2..20).step_by(2) {
            seen[y * 10 + x / 2] = Some(none);
        }
    }
    let o = (20u16, 6u16, false);
    let set = |seen: &mut Vec<Option<TileView>>, x: usize, y: usize, t: TileView| {
        seen[y * 10 + x / 2] = Some(t);
    };
    let cities = std::collections::BTreeSet::from([(6, 2)]);
    set(&mut seen, 4, 2, road);
    // Alone: the hub.
    assert_eq!(
        road_pieces(o, &seen, &std::collections::BTreeSet::new(), 4, 2, &road),
        ["road-0"]
    );
    // The city two columns east is an E neighbour.
    assert_eq!(road_pieces(o, &seen, &cities, 4, 2, &road), ["road-2"]);
    set(&mut seen, 5, 1, road);
    set(&mut seen, 3, 3, rail);
    let p = road_pieces(o, &seen, &cities, 4, 2, &road);
    assert_eq!(p, ["road-1", "road-2", "road-5"]);
    // A railroad draws rail toward railroads and the road piece elsewhere.
    let p = road_pieces(o, &seen, &cities, 4, 2, &rail);
    assert_eq!(p, ["road-1", "rail-2", "rail-5"]);
    // A city tile draws nothing, and an edge neighbour that does not exist
    // is skipped without panicking.
    assert!(road_pieces(o, &seen, &cities, 6, 2, &road).is_empty());
    set(&mut seen, 0, 0, road);
    assert_eq!(road_pieces(o, &seen, &cities, 0, 0, &road), ["road-0"]);
}

#[test]
fn installed_road_pieces_point_where_the_sheet_order_says() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let resources = Resources::load(Path::new(&home), "Original").unwrap();
    let atlas = Atlas::load(&resources).unwrap();
    let centroid = |name: &str| {
        let s = &atlas.sprites[name];
        let (mut n, mut sx, mut sy) = (0.0, 0.0, 0.0);
        for (i, p) in s.rgba.as_chunks::<4>().0.iter().enumerate() {
            if p[3] != 0 {
                n += 1.0;
                sx += (i as u32 % s.w) as f64 + 0.5;
                sy += (i as u32 / s.w) as f64 + 0.5;
            }
        }
        assert!(n > 0.0, "{name} is empty");
        (sx / n - f64::from(s.w) / 2.0, sy / n - f64::from(s.h) / 2.0)
    };
    for prefix in ["road", "rail"] {
        for (k, (dx, dy)) in ROAD_PIECES.iter().enumerate() {
            let (cx, cy) = centroid(&format!("{prefix}-{}", k + 1));
            for (c, d) in [(cx, dx), (cy, dy)] {
                if *d == 0 {
                    assert!(c.abs() < 3., "{prefix}-{} off axis: {c}", k + 1);
                } else {
                    assert!(c * f64::from(*d) > 2., "{prefix}-{} wrong way: {c}", k + 1);
                }
            }
        }
        let (cx, cy) = centroid(&format!("{prefix}-0"));
        assert!(cx.abs() < 3. && cy.abs() < 3., "{prefix} hub is off centre");
    }
}

#[test]
fn rivers_pick_the_cell_of_their_diagonal_connections() {
    use engine::player::TileView;
    let land = TileView {
        terrain: 2,
        river: false,
        special: false,
        road: false,
        rail: false,
    };
    let river = TileView {
        river: true,
        ..land
    };
    let sea = TileView {
        terrain: 10,
        ..land
    };
    let mut seen: Vec<Option<TileView>> = vec![Some(land); 60];
    let at = |x: usize, y: usize| y * 10 + x / 2;
    let grid = (20u16, 6u16, false);
    seen[at(4, 2)] = Some(river);
    // Alone: the lake cell.
    assert_eq!(river_piece(grid, &seen, 4, 2), 0);
    seen[at(5, 1)] = Some(river); // NE
    assert_eq!(river_piece(grid, &seen, 4, 2), 1);
    seen[at(3, 3)] = Some(sea); // SW
    assert_eq!(river_piece(grid, &seen, 4, 2), 1 | 4);
    seen[at(5, 3)] = Some(river); // SE
    seen[at(3, 1)] = Some(river); // NW
    assert_eq!(river_piece(grid, &seen, 4, 2), 15);
    // Edges are skipped and a wrapping world reaches the other side.
    seen[at(18, 2)] = Some(river);
    assert_eq!(river_piece(grid, &seen, 0, 0), 0);
    seen[at(19, 1)] = Some(river);
    assert_eq!(river_piece((20, 6, true), &seen, 0, 2), 8);
    assert_eq!(river_piece((20, 6, false), &seen, 0, 2), 0);
}

#[test]
fn installed_river_cells_are_indexed_by_the_sheets_connection_diagrams() {
    use crate::resources::{Mask, Rect};
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let resources = Resources::load(Path::new(&home), "Original").unwrap();
    // `Terrain2`'s "tile connections" diagrams (rows 0 and 1) draw green
    // lines toward the corners a river cell connects to: bit 0 NE, 1 SE,
    // 2 SW, 3 NW, in cell order.
    for index in 0..16u32 {
        let cell = resources
            .crop(
                "terrain2",
                Rect {
                    x: 1 + (index % 8) * 65,
                    y: 1 + (index / 8) * 33,
                    w: 64,
                    h: 32,
                },
                Mask::default(),
            )
            .unwrap();
        let mut counts = [0u32; 4];
        for (x, y, p) in cell.enumerate_pixels() {
            if p[3] != 0 && p.0[..3] == [0, 255, 0] {
                let (dx, dy) = (f64::from(x) + 0.5 - 32., f64::from(y) + 0.5 - 16.);
                if dx.abs() < 3. && dy.abs() < 2. {
                    continue;
                }
                counts[match (dx > 0., dy < 0.) {
                    (true, true) => 0,
                    (true, false) => 1,
                    (false, false) => 2,
                    (false, true) => 3,
                }] += 1;
            }
        }
        let mask = counts
            .iter()
            .enumerate()
            .fold(0, |m, (bit, n)| if *n > 2 { m | 1 << bit } else { m });
        assert_eq!(mask, index, "diagram {index} marks {counts:?}");
    }
}

#[test]
fn coastlines_read_the_three_neighbours_beside_each_diamond() {
    use engine::player::TileView;
    let sea = TileView {
        terrain: 10,
        river: false,
        special: false,
        road: false,
        rail: false,
    };
    let land = TileView { terrain: 2, ..sea };
    let at = |x: usize, y: usize| y * 10 + x / 2;
    let mut seen: Vec<Option<TileView>> = vec![Some(sea); 60];
    let grid = (20u16, 6u16, false);
    assert_eq!(coast_cells(grid, &seen, 4, 2), [0, 0, 0, 0]);
    // Land to the north touches up's middle and nothing else of the tile.
    seen[at(4, 0)] = Some(land);
    assert_eq!(coast_cells(grid, &seen, 4, 2), [2, 0, 0, 0]);
    // North-east: up's third bit, right's first bit.
    seen[at(5, 1)] = Some(land);
    assert_eq!(coast_cells(grid, &seen, 4, 2), [2 | 4, 0, 0, 1]);
    // East and south-east: right's second and third bits, down's first.
    seen[at(6, 2)] = Some(land);
    seen[at(5, 3)] = Some(land);
    assert_eq!(coast_cells(grid, &seen, 4, 2), [2 | 4, 1, 0, 1 | 2 | 4]);
    // An unseen neighbour reads as water and an edge is skipped.
    seen[at(5, 3)] = None;
    assert_eq!(coast_cells(grid, &seen, 4, 2)[3], 1 | 2);
    assert_eq!(coast_cells(grid, &seen, 0, 0), [0, 0, 0, 0]);
}

#[test]
fn installed_coast_pictures_match_the_sheets_legend_markers() {
    use crate::resources::{Mask, Rect};
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let resources = Resources::load(Path::new(&home), "Original").unwrap();
    // The legend (rows 0-2 of the block) marks land with a dark `l` glyph and
    // water with a green `w`; the pictures are the same layout three rows
    // below. Read each legend cell's land glyphs and rebuild the bit pattern
    // the port's neighbour table assigns.
    for (name, row, extra) in [("u", 0u32, 0u32), ("d", 1, 0), ("l", 2, 0), ("r", 2, 1)] {
        for v in 0..8u32 {
            let cell = resources
                .crop(
                    "terrain2",
                    Rect {
                        x: 1 + (2 * v + extra) * 33,
                        y: 378 + row * 17,
                        w: 32,
                        h: 16,
                    },
                    Mask::default(),
                )
                .unwrap();
            let land = |p: &image::Rgba<u8>| {
                let [r, g, b, a] = p.0;
                a != 0
                    && [r, g, b] != [0, 255, 0]
                    && !(r == g && g == b && (128..=140).contains(&r))
            };
            // Connected glyphs (8-neighbourhood).
            let mut seen = [[false; 32]; 16];
            let mut mask = 0u32;
            let mut glyphs = 0;
            for y in 0..16u32 {
                for x in 0..32u32 {
                    if seen[y as usize][x as usize] || !land(cell.get_pixel(x, y)) {
                        continue;
                    }
                    let (mut n, mut sx, mut sy) = (0.0, 0.0, 0.0);
                    let mut stack = vec![(x, y)];
                    seen[y as usize][x as usize] = true;
                    while let Some((cx, cy)) = stack.pop() {
                        n += 1.0;
                        sx += f64::from(cx) + 0.5;
                        sy += f64::from(cy) + 0.5;
                        for (dx, dy) in [
                            (-1i32, -1i32),
                            (0, -1),
                            (1, -1),
                            (-1, 0),
                            (1, 0),
                            (-1, 1),
                            (0, 1),
                            (1, 1),
                        ] {
                            let (nx, ny) = (cx as i32 + dx, cy as i32 + dy);
                            if (0..32).contains(&nx)
                                && (0..16).contains(&ny)
                                && !seen[ny as usize][nx as usize]
                                && land(cell.get_pixel(nx as u32, ny as u32))
                            {
                                seen[ny as usize][nx as usize] = true;
                                stack.push((nx as u32, ny as u32));
                            }
                        }
                    }
                    let (cx, cy) = (sx / n, sy / n);
                    glyphs += 1;
                    let bit = match name {
                        "u" => [(10.7, 0), (21.3, 1)]
                            .iter()
                            .find(|(l, _)| cx < *l)
                            .map_or(2, |(_, b)| *b),
                        "d" => [(10.7, 2), (21.3, 1)]
                            .iter()
                            .find(|(l, _)| cx < *l)
                            .map_or(0, |(_, b)| *b),
                        "l" => {
                            if cx < 5. {
                                1
                            } else if cy < 6.5 {
                                2
                            } else {
                                0
                            }
                        }
                        _ => {
                            if cx > 25. {
                                1
                            } else if cy < 6. {
                                0
                            } else {
                                2
                            }
                        }
                    };
                    mask |= 1 << bit;
                }
            }
            assert_eq!(
                mask, v,
                "legend {name}{v} reads {mask} from {glyphs} glyphs"
            );
        }
    }
}

#[test]
fn river_mouths_open_toward_land_rivers_beside_the_sea() {
    use engine::player::TileView;
    let sea = TileView {
        terrain: 10,
        river: false,
        special: false,
        road: false,
        rail: false,
    };
    let land = TileView { terrain: 2, ..sea };
    let river = TileView {
        river: true,
        ..land
    };
    let at = |x: usize, y: usize| y * 10 + x / 2;
    let mut seen: Vec<Option<TileView>> = vec![Some(sea); 60];
    let grid = (20u16, 6u16, false);
    assert!(river_mouths(grid, &seen, 4, 2).is_empty());
    seen[at(5, 1)] = Some(river); // NE
    seen[at(3, 3)] = Some(river); // SW
    seen[at(3, 1)] = Some(land); // NW without a river
    assert_eq!(river_mouths(grid, &seen, 4, 2), [0, 2]);
    // A river flag on an ocean tile is not a mouth.
    seen[at(5, 3)] = Some(TileView { river: true, ..sea });
    assert_eq!(river_mouths(grid, &seen, 4, 2), [0, 2]);
}

#[test]
fn installed_river_mouths_open_toward_their_corners() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let resources = Resources::load(Path::new(&home), "Original").unwrap();
    let atlas = Atlas::load(&resources).unwrap();
    for (k, (dx, dy)) in [(1., -1.), (1., 1.), (-1., 1.), (-1., -1.)]
        .iter()
        .enumerate()
    {
        let s = &atlas.sprites[&format!("mouth-{k}")];
        let (mut n, mut sx, mut sy) = (0.0, 0.0, 0.0);
        for (i, p) in s.rgba.as_chunks::<4>().0.iter().enumerate() {
            if p[3] != 0 {
                n += 1.0;
                sx += (i as u32 % s.w) as f64 + 0.5;
                sy += (i as u32 / s.w) as f64 + 0.5;
            }
        }
        let (cx, cy) = (sx / n - 32., sy / n - 16.);
        assert!(
            cx * dx > 5. && cy * dy > 0.5,
            "mouth-{k} points to ({cx}, {cy})"
        );
    }
}

/// #564: the diplomatic-incident question of a human's step. A land unit
/// beside an undefended city of a civ it holds a peace treaty with is asked
/// the original's question before the capture (ANNOYPEACE), and the capture
/// then ends the treaty; beside an ally's city the step is the original's
/// rest there, with no question.
#[test]
fn a_step_under_treaty_asks_the_incident_question_and_an_ally_is_a_rest() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let human = c.view().unwrap().observation.civ;
    let enemy = if human == 1 { 2 } else { 1 };
    let (at, units) = sea_scene(&mut c, &[(2, 0)], &[(3, None, (0, 0), false)]);
    let city_at = (at.0 + 2, at.1);
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, rules| {
            let mut settlers = w.units.iter().find(|u| u.id != 0).unwrap().clone();
            settlers.id = w.units.iter().map(|u| u.id).max().unwrap() + 1;
            (settlers.type_id, settlers.owner) = (0, enemy);
            (settlers.x, settlers.y, settlers.stack_pos) = (city_at.0, city_at.1, 0);
            (settlers.orders, settlers.carrier, settlers.goto) =
                (engine::unit_orders::NONE, None, None);
            settlers.moves_left = 3;
            w.units.push(settlers);
            let slot = w.units.len() - 1;
            let city = w.found_city(rules, slot).expect("the enemy founds a city");
            w.units[slot].id = 0;
            w.cities[city].size = 3;
            w.ai_state.alive_mask = 0xFF;
            // Contact and a peace treaty both ways.
            for (a, b) in [(human, enemy), (enemy, human)] {
                w.diplomacy[usize::from(a)][usize::from(b)] = 0x5;
            }
        });
    c.refresh();
    let unit = units[0];
    // An ally first: refused, no question.
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            w.diplomacy[usize::from(human)][usize::from(enemy)] = 0xD;
        });
    c.refresh();
    c.active = Some(unit);
    c.moving = true;
    key(&mut c, "6");
    assert!(c.modal.is_none(), "no question for an ally");
    assert!(
        matches!(
            c.view().unwrap().observation.last_result,
            Some(engine::player::OrderResult::Rested(_))
        ),
        "a step onto an ally's city is a rest: {}",
        c.status
    );
    assert_eq!(unit_tile(&c, unit), Some(at), "the unit stays outside");
    // Peace: the question, then the capture.
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            w.diplomacy[usize::from(human)][usize::from(enemy)] = 0x5;
            // The rest spent the unit's movement.
            w.units[unit.slot].moves_left = 3;
        });
    c.refresh();
    c.active = Some(unit);
    c.moving = true;
    key(&mut c, "6");
    match &c.modal {
        Some(Modal::Confirm { command, label, .. }) => {
            assert!(matches!(command, Command::OccupySure { .. }), "{command:?}");
            assert_eq!(
                label,
                "We have a peace treaty with them. Taking their city would break it. Go on?"
            );
        }
        _ => panic!("the treaty question opens: {}", c.status),
    }
    key(&mut c, "Enter");
    assert!(
        matches!(
            c.view().unwrap().observation.last_result,
            Some(engine::player::OrderResult::Occupied { razed: false, .. })
        ),
        "{}",
        c.status
    );
    assert_eq!(unit_tile(&c, unit), Some(city_at));
}

#[test]
fn installed_fortress_and_airbase_pictures_stand_on_the_tile() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let resources = Resources::load(Path::new(&home), "Original").unwrap();
    let atlas = Atlas::load(&resources).unwrap();
    // The cells are 64 x 48 with the tile's diamond in the lower 32 rows (from
    // row 16); a picture may rise above it (the airbase's buildings do) but
    // stands on the diamond: its last drawn row lies in the diamond's lower half.
    for name in ["fortress", "airbase-0", "airbase-1"] {
        let s = &atlas.sprites[name];
        assert_eq!((s.w, s.h), (64, 48), "{name}");
        let rows: Vec<u32> = s
            .rgba
            .as_chunks::<4>()
            .0
            .iter()
            .enumerate()
            .filter(|(_, p)| p[3] != 0)
            .map(|(i, _)| i as u32 / s.w)
            .collect();
        assert!(rows.len() > 80, "{name} is nearly empty");
        assert!(
            rows.iter().max().is_some_and(|y| (32..48).contains(y)),
            "{name} does not stand on its tile"
        );
    }
    // The occupied airbase draws more than the empty one (the aircraft).
    let (a, b) = (&atlas.sprites["airbase-0"], &atlas.sprites["airbase-1"]);
    let count = |s: &crate::client::atlas::Sprite| {
        s.rgba
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] != 0)
            .count()
    };
    assert!(count(b) > count(a));
}

/// View > Max Zoom In / Standard / Medium Zoom Out / Max Zoom Out (Ctrl+Z,
/// Shift+Z, Shift+X, Ctrl+X) and Show Map Grid (Ctrl+G; #610): presentation
/// only, reachable from the keys and the menu, and bound in both adapters.
#[test]
fn zoom_presets_and_the_map_grid_are_presentation_only() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let before = c.checkpoint().unwrap();
    for (k, z) in [
        ("Ctrl+z", ZOOM_MAX_IN),
        ("Shift+x", ZOOM_MEDIUM_OUT),
        ("Ctrl+x", ZOOM_MAX_OUT),
        ("Shift+z", 1.),
    ] {
        key(&mut c, k);
        assert_eq!(c.zoom, z, "{k}");
    }
    // Fifteen steps of an eighth lie between the ends (the original's levels -7 to 8).
    key(&mut c, "Ctrl+x");
    for level in -6..=8 {
        key(&mut c, "z");
        assert_eq!(c.zoom, f64::from(8 + level) / 8.);
    }
    key(&mut c, "Shift+z");
    key(&mut c, "x");
    assert_eq!(c.zoom, 0.875);
    key(&mut c, "Shift+z");
    // The steps stop at the presets' limits.
    for _ in 0..8 {
        key(&mut c, "z");
    }
    assert_eq!(c.zoom, ZOOM_MAX_IN);
    for _ in 0..16 {
        key(&mut c, "x");
    }
    assert_eq!(c.zoom, ZOOM_MAX_OUT);
    key(&mut c, "Shift+z");
    // The menu rows carry the original's labels and shortcuts.
    let rows = c.menu_items(2);
    for (label, shortcut) in [
        ("Max Zoom In", "Ctrl+Z"),
        ("Standard Zoom", "Shift+Z"),
        ("Medium Zoom Out", "Shift+X"),
        ("Max Zoom Out", "Ctrl+X"),
        ("Show Map Grid", "Ctrl+G"),
    ] {
        assert!(
            rows.iter().any(|i| i.label == label && i.key == shortcut),
            "{label}"
        );
    }
    button(&mut c, "Medium Zoom Out");
    assert_eq!(c.zoom, ZOOM_MEDIUM_OUT);
    button(&mut c, "Max Zoom In");
    assert_eq!(c.zoom, ZOOM_MAX_IN);
    key(&mut c, "Shift+z");
    // The grid: one diamond (four lines) over each drawn terrain tile.
    let count = |c: &Client| {
        let draws = c.frame().draws;
        let lines = draws
            .iter()
            .filter(|d| matches!(d, Draw::Line { width, .. } if *width == 1.))
            .count();
        let is_tile =
            |d: &Draw| matches!(d, Draw::Sprite { sprite, .. } if sprite.starts_with("terrain-"));
        (lines, map_count(c, is_tile))
    };
    let (plain, tiles) = count(&c);
    assert!(tiles > 0);
    key(&mut c, "Ctrl+g");
    assert!(c.grid);
    assert_eq!(count(&c), (plain + 4 * tiles, tiles));
    assert!(c.menu_items(2).iter().any(|i| i.label == "Hide Map Grid"));
    button(&mut c, "Hide Map Grid");
    assert!(!c.grid);
    assert_eq!(count(&c), (plain, tiles));
    assert_eq!(
        c.checkpoint().unwrap(),
        before,
        "zoom and grid are presentation"
    );
    // Both adapters send the keys: the browser's whitelist and the desktop's map.
    let js = include_str!("play.js");
    for k in ["Ctrl+z", "Ctrl+x", "Ctrl+g", "Shift+x"] {
        assert!(js.contains(&format!("\"{k}\"")), "play.js forwards {k}");
    }
}

#[test]
fn hidden_terrain_and_find_city_are_presentation_only() {
    let f = Fixture::new();
    let mut c = f.client();
    unlisted(&mut c);
    start(&mut c);
    founding(&mut c);
    let before = c.checkpoint().unwrap();
    let pieces = |c: &Client| {
        c.frame()
            .draws
            .iter()
            .filter(|d| {
                matches!(d, Draw::UnitSprite { .. })
                    || matches!(d, Draw::Sprite { sprite, .. } if sprite.starts_with("city-"))
            })
            .count()
    };
    let terrain = |c: &Client| {
        c.frame()
            .draws
            .iter()
            .filter(|d| matches!(d, Draw::Sprite { sprite, .. } if sprite.starts_with("terrain-")))
            .count()
    };
    let (shown, tiles) = (pieces(&c), terrain(&c));
    assert!(shown > 0 && tiles > 0);
    // View > Show Hidden Terrain (t): Game.txt @HIDDENTERRAIN's box, and the
    // map without units and cities while it is open.
    assert!(c
        .menu_items(2)
        .iter()
        .any(|i| i.label == "Show Hidden Terrain" && i.key == "T"));
    key(&mut c, "t");
    assert!(matches!(&c.modal, Some(Modal::Notice { title, lines })
        if *title == "Hidden Terrain" && lines[0] == "Close this box when finished viewing."));
    assert_eq!((pieces(&c), terrain(&c)), (0, tiles));
    // The box is small and leaves the land in view.
    let (x, y, w, h) = c.hidden_terrain_rect();
    assert!((w, h) == (250., 104.) && x > 700. && y > 600.);
    assert!(c.buttons().iter().all(|b| b.x >= x && b.y >= y));
    key(&mut c, "Escape");
    assert!(c.modal.is_none());
    assert_eq!(pieces(&c), shown);
    // Kingdom > Find City (Shift+C): the original's title and button; the
    // chosen city is centred.
    assert!(c
        .menu_items(1)
        .iter()
        .any(|i| i.label == "Find City" && i.key == "Shift+C"));
    key(&mut c, "Shift+c");
    assert!(matches!(c.modal, Some(Modal::FindCity)));
    let frame = c.frame();
    let has = |text: &str| {
        frame
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Text { text: t, .. } if t.contains(text)))
    };
    assert!(has("Where in the heck is . . ."));
    assert!(!c.current_choices().is_empty());
    assert!(c.action(Action::Accept).is_err(), "no city chosen yet");
    c.pan = (-5000., -5000.);
    let (id, _) = c.current_choices()[0].clone();
    c.action(Action::Choose(id)).unwrap();
    assert!(c
        .buttons()
        .iter()
        .any(|b| b.label == "Zoom To City [Enter]"));
    key(&mut c, "Enter");
    assert!(c.modal.is_none());
    assert_ne!(c.pan, (-5000., -5000.), "the map moved to the city");
    assert_eq!(c.checkpoint().unwrap(), before, "both are presentation");
    let js = include_str!("play.js");
    assert!(js.contains("\"Shift+c\""), "play.js forwards Shift+c");
    assert!(js.contains("\"t\""));
}

/// What the original's flag keeps off the map while Show Hidden Terrain's box is open (static:
/// `0x464ebc..0x466433`): rivers, farms, mines, roads, fortresses and airbases with the units and
/// cities; pollution stays, and no unseen tile appears. A small map leaves the same details out.
#[test]
fn hidden_terrain_and_a_small_map_leave_out_what_the_original_does() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    let v = c.view().unwrap();
    let u = v.observation.units[0].clone();
    let at = {
        let o = &v.observation;
        usize::from(u.y) * usize::from(o.w2) / 2 + usize::from(u.x) / 2
    };
    let mut look = |improvements: u8, road: bool, river: bool, keys: &[&str]| {
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_world_for_tests(|w, _| {
            w.map.improvements.fill(0);
            (w.map.road[at], w.map.river[at]) = (road, river);
            w.map.improvements[at] = improvements | if road { 0x10 } else { 0 };
        });
        for k in keys {
            key(&mut c, k);
        }
        let marks = map_count(&c, |d| {
            matches!(d, Draw::Sprite { sprite, .. } if [
                "irrigation", "farmland", "mine", "road-", "river-", "fortress", "airbase-",
                "pollution",
            ]
            .iter()
            .any(|name| sprite.starts_with(name)))
        });
        for _ in keys {
            key(&mut c, "Escape");
        }
        key(&mut c, "Shift+z");
        marks
    };
    // Improvements, road, river: drawn at the standard size, with the box open, at levels -4, -5, -7.
    let out = |n: usize| vec!["x"; n];
    for (what, improvements, road, river, shown) in [
        (
            "irrigation",
            0x04,
            false,
            false,
            [true, false, false, false, false],
        ),
        (
            "farmland",
            0x0c,
            false,
            false,
            [true, false, false, false, false],
        ),
        (
            "mine",
            0x08,
            false,
            false,
            [true, false, false, false, false],
        ),
        ("road", 0, true, false, [true, false, false, false, false]),
        ("river", 0, false, true, [true, false, true, true, false]),
        (
            "fortress",
            0x40,
            false,
            false,
            [true, false, true, false, false],
        ),
        (
            "airbase",
            0x42,
            false,
            false,
            [true, false, true, false, false],
        ),
        (
            "pollution",
            0x80,
            false,
            false,
            [true, true, true, false, false],
        ),
    ] {
        let none = [&[][..], &["t"], &out(4), &out(5), &out(7)].map(|k| look(0, false, false, k));
        let some = [&[][..], &["t"], &out(4), &out(5), &out(7)]
            .map(|k| look(improvements, road, river, k));
        assert_eq!([0, 1, 2, 3, 4].map(|i| some[i] > none[i]), shown, "{what}");
    }
}

/// Find City lists the player's own cities and the foreign ones its civ has seen, no other; Show
/// Hidden Terrain draws only the tiles it has seen.
#[test]
fn find_city_and_hidden_terrain_know_what_the_player_knows() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let names = |c: &mut Client| -> Vec<String> {
        key(c, "Shift+c");
        let names = c
            .current_choices()
            .into_iter()
            .map(|(_, name)| name)
            .collect();
        key(c, "Escape");
        names
    };
    assert_eq!(names(&mut c), ["Athena"]);
    let hidden = |c: &mut Client| {
        key(c, "t");
        let is_tile =
            |d: &Draw| matches!(d, Draw::Sprite { sprite, .. } if sprite.starts_with("terrain-"));
        let sprites = map_count(c, is_tile);
        key(c, "Escape");
        sprites
    };
    key(&mut c, "Ctrl+x");
    let seen = c.view().unwrap().observation.seen.iter().flatten().count();
    assert_eq!(
        hidden(&mut c),
        seen,
        "the seen tiles, all on the smallest map"
    );
    key(&mut c, "Shift+z");
    // A foreign city out of sight is in the world but in no list.
    let session = &mut c.loaded.as_mut().unwrap().session;
    session.edit_world_for_tests(|w, _| {
        let mut far = w.cities[0].clone();
        let i = w.map.visible.iter().position(|&v| v & 2 == 0).unwrap();
        let y = i / w.map.stored_w;
        (far.x, far.y) = ((2 * (i % w.map.stored_w) + y % 2) as u16, y as u16);
        (far.city_id, far.owner, far.name) = (9_999, 2, "Unheard-of".into());
        w.cities.push(far);
    });
    assert_eq!(names(&mut c), ["Athena"]);
}

/// Ending a game (#97): each end through the input path a player uses.
mod endings {
    use super::*;
    use engine::victory::Cause;

    fn game(f: &Fixture) -> Client {
        let mut c = f.client();
        c.civs = 2;
        start(&mut c);
        c
    }
    fn shown(c: &Client, needle: &str) -> bool {
        c.frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Text { text, .. } if text.contains(needle)))
    }
    fn cause(c: &Client) -> Option<Cause> {
        c.view().unwrap().ending.map(|e| e.cause)
    }
    fn end_round(c: &mut Client) {
        key(c, "Ctrl+n");
        // Ending with a unit still to move asks first.
        if matches!(c.modal, Some(Modal::Confirm { .. })) {
            key(c, "Enter");
        }
        for _ in 0..2000 {
            if c.view().unwrap().phase != Phase::Opponents {
                return;
            }
            input(c, Input::Tick);
        }
        panic!("opponents never returned control");
    }
    fn edit_world(c: &mut Client, edit: impl FnOnce(&mut engine::WorldState)) {
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_world_for_tests(|w, _| edit(w));
    }

    #[test]
    fn retiring_asks_first_then_shows_the_score_and_survives_a_load() {
        let f = Fixture::new();
        let mut c = game(&f);
        key(&mut c, "Ctrl+r");
        assert!(matches!(c.modal, Some(Modal::Retire(_))), "{}", c.status);
        // No is first and focused: Enter keeps the game.
        key(&mut c, "Enter");
        assert!(c.modal.is_none());
        assert_eq!(cause(&c), None);

        // The Game menu entry reaches the same question.
        button(&mut c, "Retire");
        button(&mut c, "Yes");
        assert_eq!(cause(&c), Some(Cause::Retired));
        assert!(matches!(c.modal, Some(Modal::Ending(_))), "{}", c.status);
        for needle in [
            "You have retired.",
            "Year: ",
            "CIVILIZATION SCORE",
            "Citizens",
            "Achievements",
            "Barbarians",
            "Total Score",
            "CIVILIZATION RATING",
        ] {
            assert!(shown(&c, needle), "{needle}");
        }
        let saved = c.checkpoint().unwrap();
        key(&mut c, "Enter");
        told_of_the_record(&mut c);
        assert!(c.modal.is_none());
        key(&mut c, "Ctrl+r");
        assert!(c.modal.is_none(), "a finished game cannot retire again");
        assert_eq!(c.checkpoint().unwrap(), saved);

        storage::save(&f.saves(), "retired", &saved).unwrap();
        let mut restored = f.client();
        button(&mut restored, "Load");
        edit(&mut restored, "retired");
        key(&mut restored, "Enter");
        assert_eq!(restored.checkpoint().unwrap(), saved);
        assert!(matches!(restored.modal, Some(Modal::Ending(_))));
    }

    #[test]
    fn retiring_uses_the_installations_words_in_their_order() {
        let f = Fixture::new();
        fs::write(
            f.rules_root().join("Original/Game.txt"),
            "@REALLYRETIRE\n@title=Synthetic title\nSynthetic question?\n\nSynthetic stay\nSynthetic leave\n\n@SCORE\nIn %STRING2 ended %STRING0 of the %STRING1.\n",
        )
        .unwrap();
        let mut c = game(&f);
        key(&mut c, "Ctrl+r");
        assert!(shown(&c, "Synthetic title") && shown(&c, "Synthetic question?"));
        let labels: Vec<_> = c.buttons().into_iter().map(|b| b.label).collect();
        let at = |l: &str| labels.iter().position(|x| x == l).unwrap();
        assert!(at("Synthetic stay") < at("Synthetic leave"));
        button(&mut c, "Synthetic leave");
        assert!(shown(&c, "ended "), "the history line");
        assert!(!shown(&c, "%STRING"));
    }

    #[test]
    fn disbanding_every_settler_shows_the_defeat() {
        let f = Fixture::new();
        let mut c = game(&f);
        for _ in 0..8 {
            if cause(&c).is_some() {
                break;
            }
            key(&mut c, "Shift+d");
            key(&mut c, "Enter");
        }
        assert_eq!(cause(&c), Some(Cause::Defeat), "{}", c.status);
        assert!(shown(&c, "Your civilization has been destroyed."));
        let labels: Vec<_> = c.buttons().into_iter().map(|b| b.label).collect();
        assert!(labels.iter().any(|l| l == "Close [Enter]"), "{labels:?}");
    }

    #[test]
    fn the_last_rivals_loss_shows_the_conquest_and_play_may_go_on() {
        let f = Fixture::new();
        let mut c = game(&f);
        edit_world(&mut c, |w| {
            for u in w.units.iter_mut().filter(|u| u.owner == 2) {
                u.id = 0;
            }
        });
        key(&mut c, " ");
        assert_eq!(cause(&c), Some(Cause::Conquest), "{}", c.status);
        assert!(shown(&c, "You have conquered the world."));
        assert!(shown(&c, "Bonus Score"));
        button(&mut c, "Yes, keep playing.");
        assert_eq!(cause(&c), None);
        assert_eq!(c.view().unwrap().phase, Phase::Human);
        assert!(c.modal.is_none());
    }

    #[test]
    fn the_year_2000_warns_and_2020_ends_the_game() {
        let f = Fixture::new();
        let mut c = game(&f);
        let mut flags = 0;
        edit_world(&mut c, |w| flags = w.research_settings.flags);
        assert_eq!(flags, 8, "a small world");
        let turn_of = |c: &Client, year| {
            let mut found = None;
            let session = &c.loaded.as_ref().unwrap().session;
            let v = session.view();
            let difficulty = session.score_names().2;
            for t in 1..2000i16 {
                let y = engine::calendar::year(t, difficulty, flags, Default::default());
                if y == year {
                    found = Some(t);
                    break;
                }
            }
            assert_eq!(v.observation.turn, 1);
            found.unwrap()
        };
        let (warn, end) = (turn_of(&c, 2000), turn_of(&c, 2020));
        edit_world(&mut c, |w| w.turn = warn - 1);
        end_round(&mut c);
        assert!(shown(&c, "Your retirement is planned"), "{}", c.status);
        key(&mut c, "Enter");
        edit_world(&mut c, |w| w.turn = end - 1);
        end_round(&mut c);
        assert_eq!(cause(&c), Some(Cause::DateLimit), "{}", c.status);
        assert!(shown(&c, "Your reign has reached its final year."));
        assert!(shown(&c, "CIVILIZATION SCORE"));
        button(&mut c, "No, I'm done.");
        told_of_the_record(&mut c);
        assert_eq!(cause(&c), Some(Cause::DateLimit));
        assert!(c.modal.is_none());
    }
}

/// A box says where the record of the game is, once its last screen is closed.
fn told_of_the_record(c: &mut Client) {
    let Some(Modal::Notice { title, .. }) = &c.modal else {
        panic!("no word of the record: {}", c.status);
    };
    assert_eq!(*title, "The record of this game");
    key(c, "Enter");
}

#[test]
fn inspection_picker_lists_original_saves_and_keeps_its_page_under_a_report() {
    let f = Fixture::new();
    let home = f.rules_root();
    for i in 0..2 * scenario::SCENARIO_ROWS {
        fs::write(home.join(format!("Original/Save{i:02}.sav")), b"invalid").unwrap();
    }
    // Files the inspector refuses: another extension, folder or depth.
    fs::create_dir_all(home.join("Original/Sub")).unwrap();
    fs::create_dir_all(home.join("Other")).unwrap();
    for name in [
        "Original/Campaign.scn",
        "Original/Sub/Deep.sav",
        "Other/Elsewhere.sav",
        // The inspector takes plain ASCII names only (#761).
        "Original/Été.SAV",
        #[cfg(unix)]
        "Original/A:B.sav",
    ] {
        fs::write(home.join(name), b"invalid").unwrap();
    }
    // Names the inspector's lookup on disk refuses (#765): two of one spelling, and a link that
    // leaves the profile. A link inside it is fine.
    let mut offered = 2 * scenario::SCENARIO_ROWS;
    #[cfg(target_os = "linux")]
    {
        fs::write(home.join("Original/Duplicate.SAV"), b"invalid").unwrap();
        fs::write(home.join("Original/duplicate.sav"), b"invalid").unwrap();
        let link = |to: &str, name: &str| {
            std::os::unix::fs::symlink(home.join(to), home.join(name)).unwrap();
        };
        link("Other/Elsewhere.sav", "Original/Leaves.sav");
        link("Original/Save00.sav", "Original/Save99.sav");
        offered += 1;
    }
    // One the player may not read (#768); root reads it all the same, and is offered it.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let locked = home.join("Original/Unreadable.sav");
        fs::write(&locked, b"invalid").unwrap();
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::File::open(&locked).is_ok() {
            fs::remove_file(&locked).unwrap();
        }
    }
    let mut c = f.client();
    button(&mut c, "Inspect ToT save / scenario");
    assert_eq!(c.scenarios.len(), offered);
    assert!(c.scenarios.iter().all(|p| p.starts_with("Original/Save")));
    // The picker and the inspector use one rule: every offered path gets past it.
    let refused = |path: &str| {
        crate::resources::original::OriginalCapture::capture(&home, path)
            .err()
            .is_some_and(|e| {
                [
                    "requires a SAV directly in Original",
                    "ambiguous",
                    "leaves the selected",
                ]
                .iter()
                .any(|why| e.contains(why))
            })
    };
    assert!(c.scenarios.iter().all(|p| !refused(p)));
    assert!(refused("Original/Été.SAV"));
    #[cfg(target_os = "linux")]
    for path in ["Original/duplicate.sav", "Original/Leaves.sav"] {
        assert!(refused(path), "{path}");
    }
    key(&mut c, "PageDown");
    assert_eq!(c.page, 1);
    let picked = c.scenarios[scenario::SCENARIO_ROWS].clone();
    button(&mut c, &picked);
    assert!(matches!(c.modal, Some(Modal::OriginalSaveReport { .. })));
    for paging in ["PageDown", "PageUp", "PageUp"] {
        key(&mut c, paging);
        assert_eq!(c.page, 1, "{paging}");
    }
    key(&mut c, "Escape");
    assert!(matches!(c.modal, Some(Modal::OriginalSaves)));
    assert_eq!(c.page, 1);
    assert!(c.buttons().iter().any(|b| b.label == picked));
}

#[test]
fn city_window_reaches_every_editable_specialist() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    // A size-20 city with every citizen a specialist: sixteen editable
    // entertainers and four fixed ones beyond the packed slots.
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            w.cities[0].size = 20;
            w.cities[0].worked = 20 << 26;
            w.cities[0].specialists = 0x5555_5555;
        });
    c.refresh();
    open_city(&mut c);
    assert_eq!(c.view().unwrap().city_citizens[0].specialists.len(), 20);
    let shown = |c: &Client| -> Vec<String> {
        c.buttons()
            .into_iter()
            .filter(|b| matches!(b.action, Action::Specialist(..)))
            .map(|b| b.label)
            .collect()
    };
    // All sixteen whose work can change stand there at once, each a face to click.
    let all: Vec<_> = (1..=16).map(|i| format!("{i}: Entertainer")).collect();
    assert_eq!(shown(&c), all);
    assert!(c
        .frame()
        .draws
        .iter()
        .any(|d| matches!(d, Draw::Text{text,..} if text.contains("17-20 stay entertainers"))));
    button(&mut c, "16: Entertainer");
    assert_eq!(c.view().unwrap().city_citizens[0].specialists[15], 2);
    assert_eq!(shown(&c)[15], "16: Tax collector");
    assert_eq!(shown(&c)[..15], all[..15]);
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| w.cities[0].worked = 12 << 26);
    c.refresh();
    assert_eq!(shown(&c).len(), 12);
}

#[test]
fn info_pane_lists_supplies_and_demands_once_the_owner_knows_trade() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            w.cities[0].route_supply = [0, -8, 13];
            w.cities[0].route_demand = [15, 4, -2];
        });
    c.refresh();
    open_city(&mut c);
    let lines = |c: &Client| -> Vec<String> {
        c.frame()
            .draws
            .into_iter()
            .filter_map(|d| match d {
                Draw::Text { text, .. } => Some(text),
                _ => None,
            })
            .collect()
    };
    assert!(!lines(&c).iter().any(|t| t.starts_with("Supplies")));
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let civ = (w.cities[0].owner & 15) as usize;
            w.techs[civ][84 / 8] |= 1 << (84 % 8);
        });
    c.refresh();
    let shown = lines(&c).join("\n");
    // The synthetic rules carry no @CARAVAN names; a used good is bracketed.
    assert!(shown.contains("Supplies: ?, (?), ?"), "{shown}");
    assert!(shown.contains("Demands: ?, ?, (?)"), "{shown}");
    assert_no_overlaps(&c, "Info with supplies");
}

/// #566: the Info pane's trade routes, below the goods as in the original (`0x4e628c`). They
/// need no Trade, follow the city shown, and with all goods and three routes the pane still
/// ends above the units present.
#[test]
fn info_pane_lists_the_citys_trade_routes() {
    let f = Fixture::new();
    let mut c = f.client();
    build_pair(&mut c);
    let home = c.view().unwrap().cities[0].slot;
    let mut partner = None;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let mut other = w.cities[home].clone();
            other.city_id = w.cities.iter().map(|c| c.city_id).max().unwrap() + 1;
            (other.x, other.name) = (other.x + 6, "Sparta".into());
            other.route_trade = 60;
            (other.route_count, other.route_partners) = (0, [-1; 3]);
            w.cities.push(other);
            let at = w.cities.len() - 1;
            partner = Some(at);
            let city = &mut w.cities[home];
            city.route_count = 1;
            city.route_partners = [at as i16, -1, -1];
            city.route_commodities = [3, 0, 0];
        });
    let partner = partner.unwrap();
    c.refresh();
    open_city(&mut c);
    assert_eq!(c.city.unwrap().slot, home);
    // (y, text) of the pane's rows between its heading and the units present.
    let pane = |c: &Client| -> Vec<(f64, String)> {
        let (px, py, pw, _) = city::INFO_PANE;
        c.frame()
            .draws
            .into_iter()
            .filter_map(|d| match d {
                Draw::Text { x, y, text, .. }
                    if x >= px && x < px + pw && y > py + 30. && y < py + 260. =>
                {
                    Some((y, text))
                }
                _ => None,
            })
            .collect()
    };
    let arrows = |c: &Client| c.view().unwrap().city_routes[0].1[0].arrows;
    assert!(arrows(&c) > 0);
    let row = format!("Spa ?: +{}", arrows(&c));
    let shown = pane(&c);
    assert_eq!(shown[0].1, row, "{shown:?}");
    assert!(texts_of(&c)
        .iter()
        .any(|t| t.starts_with("Arrow keys choose a square;")));
    let icons = |c: &Client| {
        let (px, _, pw, _) = city::INFO_PANE;
        c.frame()
            .draws
            .into_iter()
            .filter_map(|d| match d {
                Draw::Sprite { x, sprite, .. } if x >= px && x < px + pw => Some(sprite),
                _ => None,
            })
            .filter(|s| s.starts_with("yield-"))
            .collect::<Vec<_>>()
    };
    assert_eq!(icons(&c), ["yield-trade"]);
    // The other city has none; the panel stays Info and the rows follow the city.
    key(&mut c, "PageDown");
    assert_eq!(c.city.unwrap().slot, partner);
    assert!(!pane(&c).iter().any(|(_, t)| t == &row));
    key(&mut c, "PageUp");
    assert_eq!(pane(&c)[0].1, row);
    // Other panels do not show it.
    button(&mut c, "Support");
    assert!(!pane(&c).iter().any(|(_, t)| t == &row));
    button(&mut c, "Info");
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let civ = (w.cities[home].owner & 15) as usize;
            w.techs[civ][84 / 8] |= 1 << (84 % 8);
            w.cities[home].route_count = 3;
            w.cities[home].route_partners = [partner as i16; 3];
            w.cities[home].route_commodities = [3, -1, 5];
        });
    // Names long enough to break both goods lines.
    let rules = &mut c.loaded.as_mut().unwrap().resources.rules;
    let mut goods = rules.sections["IMPROVE"].clone();
    goods.rows = vec![vec!["Tapestries".into()]; 16];
    goods.raw_lines = vec!["Tapestries".into(); 16];
    rules.sections.insert("CARAVAN".into(), goods);
    c.refresh();
    let shown = pane(&c);
    let at = |t: &str| shown.iter().position(|(_, s)| s.starts_with(t)).unwrap();
    assert!(at("Supplies:") < at("Demands:") && at("Demands:") < at("Spa Tapestries: +"));
    assert!(at("Spa Tapestries: +") < at("Spa Food Supplies: -1"));
    assert!(at("Spa Food Supplies: -1") < at("Own units present: "));
    assert_eq!(icons(&c), ["yield-trade", "yield-food", "yield-trade"]);
    // One below the other, with their own line each: the goods, the three routes, the heading of the units.
    let above = &shown[..=at("Own units present: ")];
    assert!(above.len() > 2 + 3, "{shown:?}");
    assert!(
        above.windows(2).all(|w| w[1].0 - w[0].0 >= 16.),
        "{shown:?}"
    );
    tests_of_city(&c);
    assert_no_overlaps(&c, "Info with routes");
}

#[test]
fn radius_map_draws_yield_icons_on_worked_squares_and_the_centre_only() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    open_city(&mut c);
    let detail = c.view().unwrap().city_citizens[0].clone();
    let expected: usize = detail
        .radius
        .iter()
        .enumerate()
        .filter(|(k, t)| t.worked || *k == 20)
        .map(|(_, t)| city::yield_row(t.yields).len())
        .sum();
    let drawn = c
        .frame()
        .draws
        .iter()
        .filter(|d| matches!(d, Draw::Sprite { sprite, .. } if sprite.starts_with("yield-")))
        .count();
    assert_eq!(drawn, expected);
    assert!(!texts_of(&c).iter().any(|t| t.matches('/').count() == 2));
}
fn texts_of(c: &Client) -> Vec<String> {
    c.frame()
        .draws
        .into_iter()
        .filter_map(|d| match d {
            Draw::Text { text, .. } => Some(text),
            Draw::Words { parts, .. } => Some(parts.into_iter().map(|p| p.text).collect()),
            _ => None,
        })
        .collect()
}

/// Homes a second unit of the founder's type at city 0, on the city tile.
fn add_supported_unit(c: &mut Client) -> u32 {
    let id = 9001;
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let city = w.cities[0].clone();
            let mut unit = w.units[0].clone();
            unit.id = id;
            unit.type_id = 0;
            unit.owner = (city.owner & 15) as u8;
            unit.home = 0;
            unit.x = city.x;
            unit.y = city.y;
            unit.moves_left = 3;
            unit.orders = 0xff;
            w.units.push(unit);
        });
    c.refresh();
    id
}

#[test]
fn city_window_unit_rows_activate_or_disband() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let id = add_supported_unit(&mut c);
    let slot = c
        .view()
        .unwrap()
        .units
        .iter()
        .find(|u| u.id == id)
        .unwrap()
        .slot;
    open_city(&mut c);
    for panel in ["Info", "Support"] {
        button(&mut c, panel);
        assert_no_overlaps(&c, panel);
        assert!(c.buttons().iter().any(|b| b.label == "Unit…"), "{panel}");
    }
    // Activate closes the window and selects the unit where it can act.
    button(&mut c, "Unit…");
    assert!(matches!(c.modal, Some(Modal::CityUnit { .. })));
    button(&mut c, "Activate ");
    key(&mut c, "Enter");
    assert!(!c.city_open && c.modal.is_none(), "{}", c.status);
    assert_eq!(c.active.map(|e| e.slot), Some(slot));
    assert!(c.moving, "{}", c.status);
    // Disband asks first; "No" keeps the unit, "Yes" removes it.
    open_city(&mut c);
    button(&mut c, "Support");
    button(&mut c, "Unit…");
    button(&mut c, "Disband ");
    key(&mut c, "Enter");
    assert!(
        matches!(c.modal, Some(Modal::Confirm { .. })),
        "{}",
        c.status
    );
    key(&mut c, "Escape");
    assert!(c.view().unwrap().units.iter().any(|u| u.id == id));
    assert!(c.city_open);
    button(&mut c, "Unit…");
    button(&mut c, "Disband ");
    key(&mut c, "Enter");
    key(&mut c, "Enter");
    assert!(
        !c.view().unwrap().units.iter().any(|u| u.id == id),
        "{}",
        c.status
    );
    assert!(c.city_open && c.modal.is_none(), "{}", c.status);
}

/// Rename in the city window (#610): the field starts with the current name,
/// Cancel leaves it, a name the record cannot hold is refused, and the new
/// name reaches the title, the map label and a restored checkpoint.
#[test]
fn city_window_rename_changes_the_name_everywhere_and_replays() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    open_city(&mut c);
    let name = |c: &Client| c.view().unwrap().observation.cities[0].name.clone();
    button(&mut c, "Rename");
    assert_eq!(c.entry_meta().unwrap().value, "Athena");
    assert_no_overlaps(&c, "rename");
    edit(&mut c, "Sparta");
    key(&mut c, "Escape");
    assert!(c.city_open && c.modal.is_none(), "{}", c.status);
    assert_eq!(name(&c), "Athena");
    button(&mut c, "Rename");
    for bad in ["", "   ", "Sixteen letters!", "Αθήνα"] {
        edit(&mut c, bad);
        let id = c.receipts.len() as u64 + 1;
        let _ = c.input(
            c.revision,
            id,
            Input::Key {
                key: "Enter".into(),
            },
        );
        assert!(matches!(c.modal, Some(Modal::Rename { .. })), "{bad:?}");
        assert_eq!(name(&c), "Athena", "{bad:?}");
    }
    // Leading blanks become underscores, as in the original's dialog.
    edit(&mut c, "  Málaga ");
    key(&mut c, "Enter");
    assert!(c.city_open && c.modal.is_none(), "{}", c.status);
    assert_eq!(name(&c), "__Málaga");
    assert!(texts_of(&c).iter().any(|t| t == "__Málaga"));
    let saved = c.checkpoint().unwrap();
    key(&mut c, "Escape");
    assert!(
        texts_of(&c).iter().any(|t| t.contains("__Málaga")),
        "map label"
    );
    key(&mut c, "Ctrl+s");
    edit(&mut c, "renamed");
    key(&mut c, "Enter");
    key(&mut c, "Ctrl+l");
    edit(&mut c, "renamed");
    key(&mut c, "Enter");
    assert_eq!(name(&c), "__Málaga", "{}", c.status);
    assert_eq!(c.checkpoint().unwrap(), saved);
}

/// Game Options (#610): Ctrl+O and the Game menu open it, both rows start on,
/// switching them off stops mouse movement and Enter closing the city, and
/// the choice is kept for the next client.
#[test]
fn game_options_act_and_persist() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    key(&mut c, "Ctrl+o");
    assert!(matches!(c.modal, Some(Modal::Options)), "{}", c.status);
    assert_no_overlaps(&c, "options");
    button(&mut c, "[x] Move units w/ mouse (cursor arrows)");
    button(&mut c, "[x] ENTER key closes City Screen");
    assert!(!c.options.mouse_move && !c.options.enter_closes_city);
    key(&mut c, "Escape");
    button(&mut c, "Game Options");
    assert!(matches!(c.modal, Some(Modal::Options)));
    key(&mut c, "Escape");
    let again = f.client();
    assert!(!again.options.mouse_move && !again.options.enter_closes_city);
    open_city(&mut c);
    key(&mut c, "Enter");
    assert!(c.city_open, "Enter leaves the window open");
    key(&mut c, "Escape");
    assert!(!c.city_open);
    // Back on, Enter closes it again.
    key(&mut c, "Ctrl+o");
    button(&mut c, "[ ] ENTER key closes City Screen");
    key(&mut c, "Escape");
    open_city(&mut c);
    key(&mut c, "Enter");
    assert!(!c.city_open, "{}", c.status);
}

/// #567: the new-game boxes.
mod new_game {
    use super::super::setup::{Setting, Step};
    use super::*;
    use crate::client::storage::load_setup_memory;

    fn step(c: &Client) -> Step {
        c.wizard.as_ref().expect("the boxes are open").step()
    }

    fn setup_line(c: &Client) -> String {
        c.checkpoint()
            .unwrap()
            .lines()
            .find(|l| l.starts_with("setup "))
            .unwrap()
            .into()
    }

    fn title(c: &Client) -> String {
        c.wizard.as_ref().unwrap().title()
    }

    fn open(f: &Fixture, label: &str) -> Client {
        let mut c = f.client();
        c.civs = 3;
        button(&mut c, label);
        assert!(matches!(c.modal, Some(Modal::Wizard)), "{}", c.status);
        c
    }

    /// Accepts the box that is open and all behind it, and begins the game on the page.
    fn finish(c: &mut Client) {
        to_page(c);
        key(c, "Enter");
        assert!(c.wizard.is_none(), "no game: {}", c.status);
    }

    /// Accepts the box that is open and all behind it.
    fn to_page(c: &mut Client) {
        for _ in 0..20 {
            if step(c) == Step::Page {
                return focus_begin(c);
            }
            key(c, "Enter");
        }
        panic!("the boxes did not end: {}", c.status);
    }

    fn focus_begin(c: &mut Client) {
        let buttons = c.buttons();
        let begin = |b: &Button| matches!(b.action, Action::Accept);
        c.focus_button = buttons.iter().position(begin).unwrap();
    }

    /// The box itself, through its setting on the page; what was open before is accepted.
    fn walk_to(c: &mut Client, wanted: Step) {
        for _ in 0..20 {
            if step(c) == wanted {
                return;
            }
            if step(c) == Step::Page {
                break;
            }
            key(c, "Enter");
        }
        let setting = match wanted {
            Step::Page => return,
            Step::Size | Step::OwnSize => Setting::Size,
            Step::LandMass | Step::LandForm | Step::Age => Setting::Land,
            Step::Climate | Step::Temperature => Setting::Climate,
            Step::Difficulty => Setting::Difficulty,
            Step::Competition | Step::Opponent(_) => Setting::Opponents,
            Step::Barbarians => Setting::Barbarians,
            Step::Rules => Setting::Rules,
            Step::StartYear => Setting::Start,
            _ => Setting::People,
        };
        open_setting(c, setting);
        while step(c) != wanted {
            assert_ne!(step(c), Step::Page, "no box {wanted:?}");
            key(c, "Enter");
        }
    }

    fn open_setting(c: &mut Client, setting: Setting) {
        c.focus_button = place_of(c, setting);
        key(c, "Enter");
    }

    fn place_of(c: &Client, setting: Setting) -> usize {
        let is = |b: &Button| matches!(b.action, Action::Setting(s) if s == setting);
        let at = c.buttons().iter().position(is);
        at.unwrap_or_else(|| panic!("no setting {setting:?}"))
    }

    /// What the page says of a setting.
    fn value(c: &Client, setting: Setting) -> String {
        let cells = c.wizard.as_ref().unwrap().cells();
        cells
            .into_iter()
            .find(|x| x.setting == setting)
            .unwrap()
            .value
    }

    /// Each setting opens its boxes in the original's order, and Back returns to the one before and to the page.
    #[test]
    fn a_setting_opens_its_boxes_and_back_returns() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        assert_eq!(step(&c), Step::Page);
        use Step::*;
        let all: [(Setting, &[Step]); 10] = [
            (Setting::Size, &[Size]),
            (Setting::Land, &[LandMass, LandForm, Age]),
            (Setting::Climate, &[Climate, Temperature]),
            (
                Setting::World,
                &[LandMass, LandForm, Climate, Temperature, Age],
            ),
            (Setting::Difficulty, &[Difficulty]),
            (Setting::Opponents, &[Competition]),
            (Setting::Barbarians, &[Barbarians]),
            (Setting::People, &[Gender, Tribe, LeaderName, CityStyle]),
            (Setting::Rules, &[Rules]),
            (Setting::Start, &[StartYear]),
        ];
        for (setting, steps) in all {
            open_setting(&mut c, setting);
            let mut seen = Vec::new();
            while step(&c) != Page {
                seen.push(step(&c));
                assert_no_overlaps(&c, &format!("{:?}", step(&c)));
                key(&mut c, "Enter");
            }
            assert_eq!(seen, steps, "{setting:?}");
            // The focus is on the setting again, and back leads the same way.
            assert_eq!(c.focus_button, place_of(&c, setting));
            key(&mut c, "Enter");
            for _ in 1..steps.len() {
                key(&mut c, "Enter");
            }
            for want in steps.iter().rev() {
                assert_eq!(step(&c), *want);
                key(&mut c, "Escape");
            }
            assert_eq!(step(&c), Page, "{setting:?}");
        }
        key(&mut c, "Escape");
        assert!(c.wizard.is_none() && c.modal.is_none() && c.loaded.is_none());
    }

    /// A box that is left with Esc changes nothing, also where a box behind it had been accepted.
    #[test]
    fn a_box_that_is_left_changes_nothing() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        let all = |c: &Client| {
            let cells = c.wizard.as_ref().unwrap().cells();
            cells.into_iter().map(|x| x.value).collect::<Vec<_>>()
        };
        let before = all(&c);
        for setting in [Setting::World, Setting::People] {
            open_setting(&mut c, setting);
            key(&mut c, "ArrowDown");
            key(&mut c, "Enter");
            while step(&c) != Step::Page {
                key(&mut c, "ArrowDown");
                key(&mut c, "Escape");
            }
            assert_eq!(all(&c), before, "{setting:?}");
        }
        open_setting(&mut c, Setting::Size);
        key(&mut c, "ArrowDown");
        key(&mut c, "Enter");
        assert!(value(&c, Setting::Size).starts_with("Large"));
        button(&mut c, "All as usual");
        assert!(value(&c, Setting::Size).starts_with("Normal"));
    }

    /// The page stands on its stage in every width, and shows each setting with its value.
    #[test]
    fn the_page_shows_every_setting() {
        let f = Fixture::new();
        for width in [1024., 1366., 1700.] {
            let mut c = open(&f, "New game");
            c.stage_w = width;
            assert_no_overlaps(&c, "the page of a new game");
            for b in c.buttons() {
                assert!(
                    b.x >= 0. && b.x + b.w <= width && b.y + b.h <= 740.,
                    "{}",
                    b.label
                );
            }
            for what in [
                "World size",
                "Land",
                "Climate",
                "Difficulty",
                "Opponents",
                "Barbarians",
                "You are",
                "Rules",
                "Begins in",
            ] {
                assert!(has_text(&c, what), "{what}");
            }
            assert!(has_text(&c, "Begin [Enter]") && has_text(&c, "Restless"));
        }
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::Rules);
        button(&mut c, "Bloodlust (No spaceships allowed): off");
        key(&mut c, "Enter");
        assert_eq!(value(&c, Setting::Rules), "No spaceships");
        walk_to(&mut c, Step::Competition);
        key(&mut c, "ArrowDown");
        button(&mut c, "Opponents: built-in");
        to_page(&mut c);
        assert!(value(&c, Setting::Opponents).ends_with(", the original's AI"));
        finish(&mut c);
        assert!(c.checkpoint().unwrap().contains("policy original-units-1"));
    }

    #[test]
    fn the_originals_preselected_rows_start_a_game_with_barbarians_and_a_tribe() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        finish(&mut c);
        assert!(c.loaded.is_some(), "{}", c.status);
        assert_eq!(
            setup_line(&c),
            "setup 2 2 100 80 47 7 7 3 2 barbarians=2 tribe=0"
        );
    }

    /// "Custom" at the tribes: the people, what is theirs and the titles, each kept only when it is another, and shown in
    /// the game. Another tribe takes them all back.
    #[test]
    fn a_tribe_has_names_of_ones_own() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::Tribe);
        button(&mut c, "Custom");
        assert_eq!(step(&c), Step::People);
        let people = c.entry.clone();
        assert!(!people.is_empty());
        // Left again as it was, the boxes are gone from the way.
        key(&mut c, "Escape");
        assert_eq!(step(&c), Step::Tribe);
        key(&mut c, "Enter");
        assert_eq!(step(&c), Step::LeaderName);
        key(&mut c, "Escape");
        button(&mut c, "Custom");
        c.entry = "a name of more than 23 letters".into();
        key(&mut c, "Enter");
        assert_eq!(step(&c), Step::People, "{}", c.status);
        c.entry = "Sea Folk".into();
        key(&mut c, "Enter");
        assert_eq!(step(&c), Step::Adjective);
        c.entry = "Salty".into();
        button(&mut c, "Titles");
        assert_eq!(step(&c), Step::Titles);
        let rows = |c: &Client| {
            let all = c.buttons().into_iter().map(|b| b.label);
            all.filter(|l| l.starts_with('▸')).collect::<Vec<_>>()
        };
        assert_eq!(rows(&c).len(), 7);
        let usual = rows(&c)[2].clone();
        let row = usual.clone();
        button(&mut c, &row);
        assert_eq!(step(&c), Step::Title(2));
        assert!(usual.ends_with(&format!(": {}", c.entry)), "{usual}");
        c.entry = "Old Man".into();
        // Left with Escape it is the usual one, taken with Enter it is the new one.
        key(&mut c, "Escape");
        assert_eq!((step(&c), &rows(&c)[2]), (Step::Titles, &usual));
        button(&mut c, &row);
        c.entry = "Old Man".into();
        key(&mut c, "Enter");
        assert_eq!(step(&c), Step::Titles);
        assert!(rows(&c)[2].ends_with(": Old Man"), "{:?}", rows(&c));
        // Back to the first of them and forth again: all is kept.
        key(&mut c, "Escape");
        assert_eq!((step(&c), c.entry.as_str()), (Step::Adjective, "Salty"));
        key(&mut c, "Escape");
        assert_eq!((step(&c), c.entry.as_str()), (Step::People, "Sea Folk"));
        finish(&mut c);
        assert!(c.loaded.is_some(), "{}", c.status);
        let line = setup_line(&c);
        assert!(
            line.ends_with(" tribe=0 people=Sea%20Folk adjective=Salty titles=,,Old%20Man,,,,"),
            "{line}"
        );
        assert!(c.tribe_name().unwrap().ends_with(" of the Sea Folk"));
        let civ = c.view().unwrap().observation.civ;
        let title = |g| c.title_of(civ, g, |_| false);
        assert_eq!(title(2).as_deref(), Some("Old Man"));
        assert_ne!(title(1).as_deref(), Some("Old Man"));

        let f = Fixture::new();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::Tribe);
        button(&mut c, "Custom");
        c.entry = "Sea Folk".into();
        key(&mut c, "Enter");
        key(&mut c, "Escape");
        key(&mut c, "Escape");
        key(&mut c, "ArrowDown");
        finish(&mut c);
        let line = setup_line(&c);
        assert!(!line.contains("people="), "{line}");
    }

    /// "Accelerated Startup" asks for the year, and the game begins with cities made already.
    #[test]
    fn a_game_begins_later() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::StartYear);
        let rows: Vec<String> = c.buttons()[..3].iter().map(|b| b.label.clone()).collect();
        let years = [
            "● 4000 B.C. (Normal Start)",
            "○ 3000 B.C.",
            "○ 2000 B.C. (Accelerated Start)",
        ];
        assert_eq!(rows, years);
        key(&mut c, "ArrowDown");
        key(&mut c, "ArrowDown");
        finish(&mut c);
        assert!(setup_line(&c).ends_with(" start=2"), "{}", setup_line(&c));
        let view = c.view().unwrap();
        assert_eq!(view.observation.turn, 41);
        assert!(!view.cities.is_empty());

        // Left again, or at the usual year, the line says nothing of it.
        for left in [true, false] {
            let mut c = open(&f, "New game");
            walk_to(&mut c, Step::StartYear);
            if left {
                key(&mut c, "ArrowDown");
                key(&mut c, "Escape");
            }
            finish(&mut c);
            assert!(!setup_line(&c).contains("start="), "{}", setup_line(&c));
        }
    }

    /// "Select Computer Opponents": a box for each of them after their number, the three leaders of its slot and Random.
    #[test]
    fn a_game_has_the_opponents_that_are_chosen() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::Competition);
        button(&mut c, "Select Computer Opponents: off");
        key(&mut c, "Enter");
        assert_eq!(step(&c), Step::Opponent(0));
        let rows = |c: &Client| {
            let buttons = c.buttons().into_iter();
            let rows = buttons.filter(|b| matches!(b.action, Action::Pick(_)));
            rows.map(|b| b.label).collect::<Vec<_>>()
        };
        assert_eq!(rows(&c).len(), 4);
        assert!(rows(&c)[0].starts_with("● Random"), "{:?}", rows(&c));
        assert!(rows(&c)[1].contains(" (Leader "), "{:?}", rows(&c));
        key(&mut c, "Enter");
        assert_eq!(step(&c), Step::Opponent(1));
        key(&mut c, "ArrowDown");
        key(&mut c, "ArrowDown");
        let chosen = rows(&c)[2].clone();
        let people = chosen.trim_start_matches("● ");
        let people = people.split(" (").next().unwrap().to_string();
        // Back and forth again: the choice is kept.
        for back in ["Escape", "Escape", "Enter", "Enter"] {
            key(&mut c, back);
        }
        assert_eq!((step(&c), &rows(&c)[2]), (Step::Opponent(1), &chosen));
        finish(&mut c);
        assert!(c.loaded.is_some(), "{}", c.status);
        let leader: u8 = people.trim_start_matches("People ").parse().unwrap();
        let line = setup_line(&c);
        assert!(line.ends_with(&format!(" rivals=-,{leader}")), "{line}");

        // Left out again, nothing is asked and nothing written.
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::Competition);
        button(&mut c, "Select Computer Opponents: off");
        walk_to(&mut c, Step::Opponent(0));
        key(&mut c, "ArrowDown");
        key(&mut c, "Escape");
        assert_eq!(step(&c), Step::Competition);
        button(&mut c, "Select Computer Opponents: on");
        finish(&mut c);
        assert!(!setup_line(&c).contains("rivals"), "{}", setup_line(&c));
    }

    /// The other custom features, and a world of one's own size: refused outside the original's bounds, and left again by
    /// choosing a row.
    #[test]
    fn a_game_has_its_own_size_and_custom_features() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::Size);
        button(&mut c, "Custom");
        assert_eq!(step(&c), Step::OwnSize);
        assert_eq!(c.entry, "50x80");
        for wrong in ["", "60", "19x90", "251x40", "30x30", "101x100", "50x50x50"] {
            c.entry = wrong.into();
            key(&mut c, "Enter");
            assert_eq!(step(&c), Step::OwnSize, "{wrong}");
        }
        c.entry = "30 x 40".into();
        key(&mut c, "Enter");
        assert_eq!(step(&c), Step::Page);
        assert_eq!(value(&c, Setting::Size), "Custom 30x40");
        walk_to(&mut c, Step::Size);
        assert!(c.buttons().iter().any(|b| b.label == "Custom 30x40"));
        assert!(c.buttons().iter().all(|b| !b.label.starts_with('●')));
        // A row takes its place, and the box is gone from the way.
        key(&mut c, "ArrowUp");
        assert!(c.buttons().iter().any(|b| b.label == "Custom"));
        key(&mut c, "Enter");
        assert_eq!(step(&c), Step::Page);
        walk_to(&mut c, Step::Size);
        button(&mut c, "Custom");
        c.entry = "30x40".into();
        walk_to(&mut c, Step::Rules);
        for feature in [
            "Simplified Combat: off",
            "Flat World: off",
            "Don't Restart Eliminated Players: off",
        ] {
            button(&mut c, feature);
        }
        finish(&mut c);
        let line = setup_line(&c);
        assert!(line.starts_with("setup 2 2 60 40 47 "), "{line}");
        assert!(
            line.ends_with(" combat=simple world=flat restart=0"),
            "{line}"
        );
        assert!(!c.view().unwrap().observation.wraps);
    }

    /// The race is there unless it is left out for this game.
    #[test]
    fn a_game_can_leave_the_space_race_out() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::Rules);
        button(&mut c, "Bloodlust (No spaceships allowed): off");
        assert_eq!(step(&c), Step::Rules);
        // By key as well, and back.
        let at = |c: &Client| {
            let buttons = c.buttons();
            buttons
                .iter()
                .position(|b| b.label.starts_with("Bloodlust"))
                .unwrap()
        };
        c.focus_button = at(&c);
        key(&mut c, "Enter");
        assert!(c.buttons()[at(&c)].label.ends_with(": off"));
        key(&mut c, "Enter");
        c.focus_button = c
            .buttons()
            .iter()
            .position(|b| b.label == "OK [Enter]")
            .unwrap();
        finish(&mut c);
        assert!(setup_line(&c).ends_with(" race=0"), "{}", setup_line(&c));
        ready(&mut c);
        research(&mut c);
        assert!(c
            .action(Action::Ship)
            .unwrap_err()
            .contains("no space race"));
        // The next game has the race again.
        let mut c = open(&f, "New game");
        finish(&mut c);
        assert!(!setup_line(&c).contains("race"), "{}", setup_line(&c));
    }

    /// The name box proposes the tribe's next name (#117, row 30); a game saved with it needs the same lists again,
    /// and says so. The setup screen's game has no tribes and proposes nothing.
    #[test]
    fn a_new_game_proposes_the_tribes_names() {
        let f = Fixture::new();
        let lists = f.rules_root().join("Original/City.txt");
        fs::write(
            &lists,
            "@PEOPLE 0\r\nFirst Town\r\nSecond Town\r\n@STOP\r\n",
        )
        .unwrap();
        let mut c = open(&f, "New game");
        finish(&mut c);
        ready(&mut c);
        research(&mut c);
        key(&mut c, "b");
        assert!(matches!(c.modal, Some(Modal::Name)), "{}", c.status);
        assert_eq!(c.entry, "First Town");
        key(&mut c, "Enter");
        assert_eq!(c.view().unwrap().cities.len(), 1, "{}", c.status);
        let session = |c: &Client| c.loaded.as_ref().unwrap().session.proposed_city_name();
        assert_eq!(session(&c).as_deref(), Some("Second Town"));
        let text = c.checkpoint().unwrap();
        assert!(text.contains(" city-names ") && !text.contains("Town"));
        c.modal = None;
        key(&mut c, "Ctrl+s");
        edit(&mut c, "towns");
        key(&mut c, "Enter");
        let load = |c: &mut Client| {
            key(c, "Ctrl+l");
            edit(c, "towns");
            key(c, "Enter");
        };
        load(&mut c);
        assert_eq!(c.checkpoint().unwrap(), text);
        fs::remove_file(&lists).unwrap();
        let mut c = f.client();
        start(&mut c);
        assert_eq!(session(&c), None);
        load(&mut c);
        assert!(!c.checkpoint().unwrap().contains(" city-names "));
        assert!(c.status.contains("City.txt"), "{}", c.status);
    }

    #[test]
    fn every_choice_reaches_the_game_and_is_remembered() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::Size);
        key(&mut c, "ArrowUp"); // Small
        walk_to(&mut c, Step::LandMass);
        key(&mut c, "ArrowDown");
        walk_to(&mut c, Step::LandForm);
        key(&mut c, "ArrowUp");
        walk_to(&mut c, Step::Climate);
        key(&mut c, "ArrowDown");
        walk_to(&mut c, Step::Temperature);
        key(&mut c, "ArrowUp");
        walk_to(&mut c, Step::Age);
        key(&mut c, "ArrowDown");
        walk_to(&mut c, Step::Barbarians);
        key(&mut c, "ArrowDown");
        walk_to(&mut c, Step::Gender);
        key(&mut c, "ArrowDown");
        walk_to(&mut c, Step::Tribe);
        key(&mut c, "ArrowRight"); // leader 11
        walk_to(&mut c, Step::LeaderName);
        assert_eq!(c.entry, "Partner 11");
        edit(&mut c, "Ada Lovelace");
        key(&mut c, "Enter");
        assert_eq!(step(&c), Step::CityStyle);
        key(&mut c, "ArrowDown");
        key(&mut c, "ArrowDown");
        finish(&mut c);
        assert!(c.loaded.is_some(), "{}", c.status);
        assert_eq!(
            setup_line(&c),
            "setup 2 2 80 50 65 7 7 3 2 barbarians=3 tribe=11 female=1 style=2 \
             name=Ada%20Lovelace form=-1 climate=1 temperature=-1 age=1"
        );
        assert_eq!(c.tribe_name().unwrap(), "Ada Lovelace of the People 11");
        // Slot 5 moves after the lower slots.
        ready(&mut c);
        research(&mut c);
        assert!(has_text(&c, "Ada Lovelace of the People 11"));
        key(&mut c, "b");
        assert!(
            matches!(c.modal, Some(Modal::Name)),
            "{} {:?}",
            c.status,
            c.active
        );
        edit(&mut c, "Athena");
        key(&mut c, "Enter");
        // The first city has the palace, which shows one size larger (`0x5384a4`).
        assert!(c
            .frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Sprite { sprite, .. } if sprite == "city-2-1")));

        let memory = load_setup_memory(&f.saves()).unwrap().new_game.unwrap();
        assert_eq!(
            (memory.tribe, memory.female, memory.style),
            (11, true, Some(2))
        );
        assert_eq!(memory.name.as_deref(), Some("Ada Lovelace"));
        // The plain start keeps the remembered choices and the old game.
        let mut c = f.client();
        start(&mut c);
        assert!(setup_line(&c).starts_with("setup 1 "), "{}", setup_line(&c));
        assert_eq!(c.tribe_name(), None);
        assert_eq!(
            load_setup_memory(&f.saves()).unwrap().new_game,
            Some(memory)
        );
        // The next sequence starts from them.
        let mut c = open(&f, "New game");
        finish(&mut c);
        assert!(setup_line(&c).contains("tribe=11 female=1 style=2 name=Ada%20Lovelace"));
    }

    fn has_text(c: &Client, needle: &str) -> bool {
        c.frame()
            .draws
            .iter()
            .any(|d| matches!(d, Draw::Text { text, .. } if text.contains(needle)))
    }

    #[test]
    fn the_next_new_game_has_the_world_chosen_last() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::LandMass);
        key(&mut c, "ArrowDown"); // Large
        walk_to(&mut c, Step::LandForm);
        key(&mut c, "ArrowUp"); // Archipelago
        walk_to(&mut c, Step::Climate);
        key(&mut c, "ArrowUp");
        walk_to(&mut c, Step::Temperature);
        key(&mut c, "ArrowDown");
        walk_to(&mut c, Step::Age);
        key(&mut c, "ArrowDown");
        finish(&mut c);
        let custom = |f: &Fixture| {
            let m = load_setup_memory(&f.saves()).unwrap().new_game.unwrap();
            [m.mass, m.form, m.climate, m.temperature, m.age]
        };
        assert_eq!(custom(&f), [2, 0, 0, 2, 2]);

        // The next game begins with them, and "All as usual" takes them away.
        let mut c = open(&f, "New game");
        assert_eq!(value(&c, Setting::Land), "Large, archipelago, old");
        button(&mut c, "All as usual");
        assert_eq!(value(&c, Setting::Land), "Normal, varied");
        finish(&mut c);
        assert_eq!(
            setup_line(&c),
            "setup 2 2 100 80 47 7 7 5 2 barbarians=2 tribe=0"
        );
        assert_eq!(custom(&f), [1, 1, 1, 1, 1]);

        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::LandMass);
        key(&mut c, "ArrowDown");
        finish(&mut c);
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::LandMass);
        assert!(has_text(&c, "● Large"));
    }

    #[test]
    fn a_random_land_form_follows_the_land_mass() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::LandForm);
        let w = c.wizard.as_mut().unwrap();
        // Rows 0 to 2; a draw divisible by three copies the land mass, else Varied.
        for mass in 0..3 {
            for (draw, form) in [(0, mass), (1, 1), (2, 1), (3, mass), (u32::MAX, mass)] {
                (w.chosen.mass, w.chosen.form) = (mass, 2);
                w.pick_random(draw);
                assert_eq!(w.chosen.form, form, "mass {mass}, draw {draw}");
                assert_eq!(w.chosen.mass, mass);
            }
        }
        // The button, with Normal land mass, can only give Varied.
        w.chosen.mass = 1;
        for _ in 0..30 {
            button(&mut c, "Random");
            assert_eq!(c.wizard.as_ref().unwrap().chosen.form, 1);
        }
    }

    #[test]
    fn the_setup_screen_names_the_barbarian_level_of_a_plain_start() {
        let f = Fixture::new();
        let mut c = f.client();
        button(&mut c, "Options");
        assert!(has_text(&c, "barbarians at Villages Only"));
        assert!(!has_text(&c, "no barbarians"));
    }

    #[test]
    fn a_name_too_long_stays_on_its_box_and_an_emptied_one_is_the_tribes() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::LeaderName);
        edit(&mut c, "abcdefghijklmnopqrstuvwx");
        key(&mut c, "Enter");
        assert!(c.status.contains("at most 23 characters"), "{}", c.status);
        assert_eq!(step(&c), Step::LeaderName);
        edit(&mut c, "  ");
        key(&mut c, "Enter");
        finish(&mut c);
        assert!(!setup_line(&c).contains("name="), "{}", setup_line(&c));
    }

    #[test]
    fn a_long_name_leaves_the_tribe_alone_in_the_menu_bar() {
        let f = Fixture::new();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::LeaderName);
        edit(&mut c, "Ann of the Hill");
        finish(&mut c);
        ready(&mut c);
        let bar = |c: &Client| {
            c.frame()
                .draws
                .iter()
                .find_map(|d| match d {
                    Draw::Text { text, y, .. } if *y == 8. => Some(text.clone()),
                    _ => None,
                })
                .unwrap()
        };
        assert!(
            bar(&c).starts_with("Ann of the Hill of the People 0"),
            "{}",
            bar(&c)
        );
        // A tribe name long enough to overflow, which the fixture's are not.
        c.loaded
            .as_mut()
            .unwrap()
            .session
            .edit_world_for_tests(|w, _| {
                let me = w.civs.iter_mut().find(|e| e.style.is_some() && e.id == 1);
                me.unwrap().plural = "Carthaginians of the Far Shore".into();
            });
        assert!(
            bar(&c).starts_with("Carthaginians of the Far Shore"),
            "{}",
            bar(&c)
        );
    }

    #[test]
    fn the_box_words_come_from_the_install_when_it_has_them() {
        let f = Fixture::new();
        fs::write(
            f.rules_root().join("Original/Game.txt"),
            "@SIZEOFMAP\n@title=How big?\n@options\nTiny\nMiddling\nHuge\n\n\
             @BARBARITY\n@title=How rough?\n@options\nOne\nTwo\n\n",
        )
        .unwrap();
        let mut c = open(&f, "New game");
        assert_eq!(value(&c, Setting::Size), "Middling 50x80");
        walk_to(&mut c, Step::Size);
        assert_eq!(title(&c), "How big?");
        assert!(has_text(&c, "● Middling"));
        walk_to(&mut c, Step::Barbarians);
        // A box with another number of choices keeps the client's own rows.
        assert_eq!(title(&c), "How rough?");
        assert!(has_text(&c, "● Restless Tribes"));
    }

    #[test]
    fn a_woman_is_remembered_by_the_womens_titles_and_contacts_name_leaders() {
        let f = Fixture::new();
        fs::write(
            f.rules_root().join("Original/Game.txt"),
            "@MALEFAME\n@options\nHis title\n\n@FEMALEFAME\n@options\nHer title\n\n",
        )
        .unwrap();
        let mut c = open(&f, "New game");
        walk_to(&mut c, Step::Gender);
        key(&mut c, "ArrowDown");
        finish(&mut c);
        research(&mut c);
        let other = {
            let session = &mut c.loaded.as_mut().unwrap().session;
            let other = session.view().observation.civ;
            let mut found = 0;
            session.edit_world_for_tests(|w, _| {
                found = w.civs.iter().map(|e| e.id).find(|&i| i != other).unwrap();
                w.diplomacy[usize::from(other)][usize::from(found)] |= 0x1;
            });
            found
        };
        let view = c.view().unwrap();
        let contact = view
            .contacts
            .iter()
            .find(|k| k.civilization == other)
            .expect("a contact");
        assert!(contact.name.contains(" of the People "), "{}", contact.name);
        key(&mut c, "Ctrl+r");
        button(&mut c, "Yes");
        assert!(has_text(&c, "Her title"), "{}", c.status);
    }
}

/// #23: a world one round from trouble. The human's one city, "Athena", stands on grassland with
/// a Nuclear Plant, too many people to keep content, and every advance but Environmentalism,
/// Fusion Power and Sanitation; the warming pressure is `pressure`, with polluted land far away.
pub(super) fn dirty_scene(c: &mut Client, pressure: i8) {
    founding(c);
    c.loaded
        .as_mut()
        .unwrap()
        .session
        .edit_world_for_tests(|w, _| {
            let human = w.human_mask.trailing_zeros() as usize;
            w.difficulty = 5;
            w.techs[human] = [0xff; 32];
            for lacking in [26, 32, 74] {
                w.techs[human][lacking / 8] &= !(1 << (lacking % 8));
            }
            w.techs[human][12] = 0;
            w.research[human].acquired = 100;
            let city = &mut w.cities[0];
            (city.size, city.food_box) = (20, 0);
            city.buildings = [0; 5];
            city.buildings[2] = 1 << (21 - 16);
            let (x, y) = (i32::from(city.x), i32::from(city.y));
            let width = 2 * w.map.stored_w as i32;
            for dy in -4..=4 {
                for dx in -4..=4 {
                    let at = ((x + dx).rem_euclid(width) as u16, (y + dy) as u16);
                    if (dx + dy) % 2 != 0 || y + dy < 0 {
                        continue;
                    }
                    if let Some(i) = w.map.stored_index(at.0, at.1) {
                        w.map.terrain[i] = 2;
                        w.map.visible[i] |= 1 << human;
                    }
                }
            }
            w.warming.live.polluted = 100;
            w.warming.live.pressure = pressure;
        });
    c.refresh();
}

/// Ends the turn and plays to the next, up to the first box that is not a choice.
pub(super) fn dirty_turn(c: &mut Client) {
    let turn = c.view().unwrap().observation.turn;
    key(c, "Ctrl+n");
    if matches!(c.modal, Some(Modal::Confirm { .. })) {
        key(c, "Enter");
    }
    ready(c);
    research(c);
    assert_eq!(c.view().unwrap().observation.turn, turn + 1, "{}", c.status);
}

pub(super) fn news_box(c: &Client) -> Vec<String> {
    match &c.modal {
        Some(Modal::Notice { title, lines }) => {
            assert_eq!(*title, "Newspaper");
            let drawn = texts_of(c);
            assert!(lines.iter().all(|l| drawn.contains(l)), "{drawn:?}");
            lines.clone()
        }
        _ => panic!("the news box opens: {} {:?}", c.status, c.notice_log),
    }
}

fn log_lines(c: &Client) -> Vec<&str> {
    c.notice_log.iter().map(|(_, l)| l.as_str()).collect()
}

/// #23: the warming, which belongs to the change of the year, and the pollution and meltdown of the city turn after it are
/// logged in that order, and one box tells of the first and the last.
#[test]
fn a_polluted_turn_opens_one_box_and_logs_every_notice_in_order() {
    let f = Fixture::new();
    let mut c = f.client();
    unlisted(&mut c);
    start(&mut c);
    dirty_scene(&mut c, 16);
    dirty_turn(&mut c);
    let ours = [
        "The world has warmed: coasts turn to swamp and jungle, other land dries out.",
        "The land near Athena is polluted.",
        "The Nuclear Plant in Athena has melted down.",
    ];
    let lines = log_lines(&c);
    let told: Vec<&str> = lines.iter().copied().filter(|l| ours.contains(l)).collect();
    assert_eq!(told, ours, "{lines:?}");
    // The city is in disorder too, and says so before its other news.
    let shown = news_box(&c).join(" ");
    assert_eq!(
        shown,
        [ours[0], "Athena is in disorder.", ours[2]].join(" ")
    );
    let logged = c.notice_log.len();
    let before = c.checkpoint().unwrap();
    key(&mut c, "Enter");
    assert!(c.modal.is_none(), "one box a turn");
    key(&mut c, "c");
    assert_eq!(c.notice_log.len(), logged, "a turn is logged once");
    assert_eq!(c.checkpoint().unwrap(), before, "presentation only");
    assert!(c.modal.is_none());
}

/// The warning before the world warms, in the words of the player's `Game.txt`.
#[test]
fn the_pollution_notices_read_the_installs_words() {
    let f = Fixture::new();
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@POLLUTION\n@title=Adviser\nSmoke at %STRING0.\n\n@CHERNOBYL\n@title=News\nBoom in %STRING0!\nOh dear!\n\n\
         @FEARWARMING\n@width=320\n@title=News\nIt gets hot.\n\n@GLOBALWARMING\nIt is hot.\n\n"
            .replace("\\\n", "\n"),
    )
    .unwrap();
    let mut c = f.client();
    unlisted(&mut c);
    start(&mut c);
    dirty_scene(&mut c, 11);
    dirty_turn(&mut c);
    // The change of the year comes first, then the turn of the cities.
    assert_eq!(
        news_box(&c),
        [
            "It gets hot.",
            "Athena is in disorder.",
            "Boom in Athena! Oh dear!"
        ]
    );
    let lines = log_lines(&c);
    assert!(lines.contains(&"Smoke at Athena."), "{lines:?}");
    assert!(!lines.contains(&"It is hot."), "{lines:?}");
}

/// Many reports in one turn make one short box; the log has every one, and pollution alone opens
/// no box at all.
#[test]
fn many_pollution_notices_never_bury_the_player() {
    use engine::human::Notice;
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    founding(&mut c);
    let mut v = c.view().unwrap();
    v.notices = (0..40).map(Notice::Pollution).collect();
    assert_eq!(c.pollution_news(&v).len(), 40);
    c.open_news(&v);
    assert!(c.modal.is_none(), "the log is enough for pollution");
    v.notices.extend((0..9).map(Notice::Meltdown));
    v.notices.push(Notice::Warmed);
    assert_eq!(c.pollution_news(&v).len(), 50);
    c.city_open = true;
    c.open_news(&v);
    assert!(c.modal.is_none(), "the city window comes first");
    c.city_open = false;
    c.modal = Some(Modal::Help);
    c.open_news(&v);
    assert!(matches!(c.modal, Some(Modal::Help)), "a choice comes first");
    c.modal = None;
    c.open_news(&v);
    let shown = news_box(&c);
    assert!(shown.len() <= 6, "{shown:?}");
    assert_eq!(shown[0], "The Nuclear Plant in Athena has melted down.");
    assert_eq!(shown[3], "6 more meltdowns: see World > Messages.");
    key(&mut c, "Escape");
    c.open_news(&v);
    assert!(c.modal.is_none(), "told once");
}

/// A new scenario asks for the events of the turn it begins on; a save of one being played does
/// not. Self-skips without `CIVTOT_HOME`.
#[test]
fn installed_new_scenarios_ask_for_their_opening_events() {
    let Some(home) = std::env::var_os("CIVTOT_HOME").map(std::path::PathBuf::from) else {
        return;
    };
    let f = Fixture::new();
    for (path, asks) in [
        ("FallRome/ROMFALL.scn", true),
        ("Scenario/FallRome/429dec.sav", false),
    ] {
        if !home.join(path).is_file() {
            continue;
        }
        let mut c = Client::new(home.display().to_string(), f.0.join("opening-saves"));
        // The original's AI has corrections of its own besides.
        c.scenario_opponents = Some(AiPolicy::BuiltIn1);
        c.pick_scenario(path).unwrap();
        let Some(Modal::ScenarioStart(choice)) = c.modal.clone() else {
            panic!("preflight: {}", c.status);
        };
        c.start_scenario(&choice).unwrap();
        let text = c.checkpoint().unwrap();
        assert_eq!(text.contains(" opening-events"), asks, "{path}");
        // Its rules close a terrain, and both ways to begin keep units off it.
        assert!(text.contains(" close-terrain\n"), "{path}");
        // Its Assassin is destroyed after attacking, and it asks ToTPP for rules about battles and movement. It
        // has a type with the submarine's flag.
        const SHIPS_AS_ORIGINAL: u64 = 16777216;
        const MOOD_AS_ORIGINAL: u64 = 1073741824;
        // Its file leaves the space race out, and only this keeps the parts out of its cities.
        const SPACESHIP: u64 = 4294967296;
        // Its world is flat.
        const FLAT_EDGES: u64 = 137438953472;
        let which = 7733277
            | FLAT_EDGES
            // It has units with extended sight, and submarines.
            | 274877906944
            // It has ships without a hold, which barbarians may sail.
            | 549755813888
            | 1099511627776
            // And ships at all.
            | 4398046511104
            // A Go To takes an empty enemy city, in every new game.
            | 17592186044416
            | SHIPS_AS_ORIGINAL
            | MOOD_AS_ORIGINAL
            | SPACESHIP
            | engine::totpp::UNASKED
            | engine::totpp::SCENARIO_RULES
            | engine::totpp::SCENARIO_MOVEMENT;
        // The file has another number of people for the player than the cities; a round that goes on has counted them.
        let counted = if asks { 268435456 } else { 0 };
        let asked = format!(" corrections {}\n", which | counted);
        assert!(text.contains(&asked), "{path}");
        // New cities are called after the tribes' lists, from where the file stands.
        assert!(text.contains(" city-names "), "{path}");
        let session = &c.loaded.as_ref().unwrap().session;
        assert!(
            session.proposed_city_name().is_some_and(|n| !n.is_empty()),
            "{path}"
        );
    }
}

/// A game whose first unit goes round a railroad loop on its way to the returned tile
/// (`engine::tests_support::rail_loop_save`), started the way a player opens a saved game.
/// `standing`: the unit has the Go To already.
pub(super) fn rail_loop_scene(f: &Fixture, standing: bool) -> (Client, Entity, (u16, u16)) {
    let (from, to) = ((23, 7), (40, 32));
    fs::write(
        f.rules_root().join("Original/Rail.sav"),
        engine::tests_support::rail_loop_save(from, to, standing),
    )
    .unwrap();
    let mut c = f.client();
    c.pick_scenario("Original/Rail.sav").unwrap();
    let Some(Modal::ScenarioStart(choice)) = c.modal.clone() else {
        panic!("preflight: {}", c.status);
    };
    c.start_scenario(&choice).unwrap();
    research(&mut c);
    c.modal = None;
    let unit = c.view().unwrap().units[0];
    assert_eq!(unit_tile(&c, unit), Some(from));
    (c, unit, to)
}

/// The box "Continue moving unit?" is up for `unit`, with these words, Yes before No.
pub(super) fn assert_long_move_box(c: &Client, unit: Entity, words: [&str; 4]) {
    assert!(
        matches!(&c.modal, Some(Modal::LongMove { unit: u, .. }) if *u == unit),
        "{}",
        c.status
    );
    let texts = texts_of(c);
    for word in words {
        assert!(texts.iter().any(|t| t == word), "{word}: {texts:?}");
    }
    let buttons = c.buttons();
    let at = |label: &str| buttons.iter().find(|b| b.label == label).unwrap().x;
    assert!(at(words[2]) < at(words[3]), "Yes first");
}

pub(super) const LONG_MOVE_OURS: [&str; 4] =
    ["A long journey", "Shall this unit go on?", "Yes", "No"];

/// Row 14: a Go To round a railroad loop asks the person in the installed words; Yes walks on and
/// asks again, No and Esc stop the unit, awake and with its movement.
#[test]
fn a_long_go_to_asks_whether_to_continue() {
    let f = Fixture::new();
    fs::write(
        f.rules_root().join("Original/Game.txt"),
        "@LONGMOVE\n@width=320\n@title=Far\nWalk on?\n\nAye\nNay\n\n@LONGMOVE2\nNo.\n",
    )
    .unwrap();
    let words = ["Far", "Walk on?", "Aye", "Nay"];
    for stop in ["Escape", "Nay"] {
        let (mut c, unit, to) = rail_loop_scene(&f, false);
        c.order(Command::GoTo { unit, to }).unwrap();
        for _ in 0..5 {
            assert_long_move_box(&c, unit, words);
            key(&mut c, "Enter");
        }
        assert_long_move_box(&c, unit, words);
        button(&mut c, "Aye");
        assert_long_move_box(&c, unit, words);
        // The box cannot be passed over: another key leaves it there.
        key(&mut c, "Ctrl+n");
        assert_long_move_box(&c, unit, words);
        if stop == "Escape" {
            key(&mut c, stop);
        } else {
            button(&mut c, stop);
        }
        assert!(c.modal.is_none(), "{}", c.status);
        let v = c.view().unwrap();
        assert!(v
            .observation
            .unit_orders
            .iter()
            .all(|&(i, o)| i != unit.slot || o == engine::unit_orders::NONE));
        let left = v.observation.units.iter().find(|u| u.index == unit.slot);
        assert!(left.unwrap().moves_left > 0);
        assert_eq!(
            (c.active, c.moving),
            (Some(unit), true),
            "it asks for orders"
        );
    }
}

/// A game with two Settlers of the player's, the first automated already when `marked`
/// (`engine::tests_support::automated_save`); on railroads or on bare land.
fn automated_scene(f: &Fixture, marked: bool, rails: bool) -> (Client, [Entity; 2]) {
    fs::write(
        f.rules_root().join("Original/Auto.sav"),
        engine::tests_support::automated_save(marked, rails),
    )
    .unwrap();
    let mut c = f.client();
    c.pick_scenario("Original/Auto.sav").unwrap();
    let Some(Modal::ScenarioStart(choice)) = c.modal.clone() else {
        panic!("preflight: {}", c.status);
    };
    c.start_scenario(&choice).unwrap();
    research(&mut c);
    c.modal = None;
    let units = c.view().unwrap().units;
    let units = [units[0], units[1]];
    c.schedule_unit(None, true);
    (c, units)
}

fn moves_of(c: &Client, unit: Entity) -> u32 {
    let units = c.view().unwrap().observation.units;
    units
        .iter()
        .find(|u| u.index == unit.slot)
        .unwrap()
        .moves_left
}

/// Automate Settler (#560): K, or the Orders menu, sets the unit to work, the panel says "Auto", the map has a
/// `*`, the rotation goes past it, and Activate takes it back. Both clients share this code and the key.
#[test]
fn k_automates_settlers_until_they_are_activated() {
    let f = Fixture::new();
    for by_menu in [false, true] {
        let (mut c, [unit, other]) = automated_scene(&f, false, false);
        assert_eq!((c.active, c.moving), (Some(unit), true));
        let panel = |c: &Client, name: &str| texts_of(c).iter().any(|t| t.starts_with(name));
        let settlers = c.unit_label(unit.slot).unwrap();
        let auto = format!("Auto {settlers}");
        assert!(!panel(&c, &auto) && !panel(&c, "*"));
        if by_menu {
            button(&mut c, "Automate Settler");
        } else {
            key(&mut c, "k");
        }
        assert_eq!(c.status, "automated");
        assert_eq!(c.view().unwrap().automated, [unit.slot]);
        assert_eq!(moves_of(&c, unit), 0, "it went to work at once");
        assert_eq!((c.active, c.moving), (Some(other), true), "the next unit");
        // The unit in hand is the other; the one at work has at most a key beside it.
        assert!(!texts_of(&c).contains(&auto), "{:?}", texts_of(&c));
        key(&mut c, " ");
        end_round(&mut c);
        // The turn begins with the unit still at work; the player is asked for the other alone.
        assert_eq!((c.active, c.moving), (Some(other), true), "{}", c.status);
        assert_eq!(c.view().unwrap().automated, [unit.slot]);
        c.inspect = unit_tile(&c, unit);
        c.moving = false;
        c.active = Some(unit);
        assert!(panel(&c, &auto) && panel(&c, "*"), "{:?}", texts_of(&c));
        // Both may stand on one tile, whose units A then lists.
        key(&mut c, "a");
        if let Some(Modal::Units { units, .. }) = c.modal.clone() {
            assert!(texts_of(&c).iter().any(|t| t.contains(&auto)));
            let own = units.iter().copied().find(|&e| e == unit).unwrap();
            c.action(Action::Unit(own)).unwrap();
            c.modal = None;
        }
        assert!(c.view().unwrap().automated.is_empty(), "{}", c.status);
        assert_eq!(c.active, Some(unit));
        assert!(!panel(&c, "*") && !panel(&c, &auto));
        let text = c.checkpoint().unwrap();
        assert!(text.contains(&format!(" automate {} {}\n", unit.slot, unit.id)));
    }
    let js = include_str!("play.js");
    assert!(js.contains("/^[abvcwzxfghiknprmeostl123456789?.]$/"), "k");
}

/// On railroads the automated unit asks "Continue moving unit?"; "No" gives it back to the player.
#[test]
fn an_automated_unit_asks_in_the_box_and_no_gives_it_back() {
    let f = Fixture::new();
    // A scenario starts with a drawn seed, and with some the unit finds work before the box comes up.
    let (mut c, unit) = (0..40)
        .find_map(|_| {
            let (mut c, [unit, _]) = automated_scene(&f, false, true);
            key(&mut c, "k");
            matches!(c.modal, Some(Modal::LongMove { .. })).then_some((c, unit))
        })
        .expect("a unit that goes to and fro");
    assert_long_move_box(&c, unit, LONG_MOVE_OURS);
    assert_eq!(c.view().unwrap().automated, [unit.slot]);
    key(&mut c, "Enter");
    // It goes on: to the next box, or until it finds work.
    if c.modal.is_none() {
        assert_eq!(moves_of(&c, unit), 0, "{}", c.status);
        return;
    }
    assert_long_move_box(&c, unit, LONG_MOVE_OURS);
    key(&mut c, "Escape");
    assert!(c.modal.is_none(), "{}", c.status);
    assert!(c.view().unwrap().automated.is_empty());
    assert_eq!(
        (c.active, c.moving),
        (Some(unit), true),
        "it is the player's"
    );
}

/// A loaded save with an automated unit: it is no unit to order, and it begins to work with the first order,
/// unless the player takes it in hand.
#[test]
fn a_saved_automated_unit_goes_on_working() {
    let f = Fixture::new();
    let (mut c, [unit, other]) = automated_scene(&f, true, false);
    assert_eq!((c.active, c.moving), (Some(other), true));
    assert!(moves_of(&c, unit) > 0);
    key(&mut c, " ");
    assert_eq!(moves_of(&c, unit), 0, "it works");
    assert_eq!(c.view().unwrap().automated, [unit.slot]);
    assert!(c.checkpoint().unwrap().contains(" automate "));

    let (mut c, [unit, _]) = automated_scene(&f, true, false);
    c.action(Action::Unit(unit)).unwrap();
    assert!(c.view().unwrap().automated.is_empty());
    assert!(!c.checkpoint().unwrap().contains(" automate "));
    assert_eq!((c.active, c.moving), (Some(unit), true));
}

/// The waiting box survives a save and a reload, by the player's own keys, and the reloaded game
/// goes on as the first one does. Without the install's words the client's own are shown.
#[test]
fn a_long_move_box_survives_a_save_and_a_reload() {
    let f = Fixture::new();
    let (mut c, unit, to) = rail_loop_scene(&f, false);
    c.order(Command::GoTo { unit, to }).unwrap();
    key(&mut c, "Enter");
    assert_long_move_box(&c, unit, LONG_MOVE_OURS);
    save_from_menu(&mut c);
    edit(&mut c, "on-the-rails");
    key(&mut c, "Enter");
    assert_long_move_box(&c, unit, LONG_MOVE_OURS);
    let saved = c.checkpoint().unwrap();

    let mut again = f.client();
    again.action(Action::Load).unwrap();
    edit(&mut again, "on-the-rails");
    key(&mut again, "Enter");
    assert_long_move_box(&again, unit, LONG_MOVE_OURS);
    assert_eq!(again.checkpoint().unwrap(), saved);
    for c in [&mut c, &mut again] {
        key(c, "Enter");
        assert_long_move_box(c, unit, LONG_MOVE_OURS);
        key(c, "Escape");
        assert!(c.modal.is_none());
    }
    assert_eq!(again.checkpoint().unwrap(), c.checkpoint().unwrap());
}

/// A Go To left standing asks when the person's next turn begins; a game without any Go To is
/// never told to ask, so its checkpoint is what it was.
#[test]
fn a_standing_long_go_to_asks_at_the_turns_start() {
    let f = Fixture::new();
    let (mut c, unit, _) = rail_loop_scene(&f, true);
    end_round(&mut c);
    assert_long_move_box(&c, unit, LONG_MOVE_OURS);
    assert!(c.checkpoint().unwrap().contains("ask-long-moves"));
    assert!(c.checkpoint().unwrap().contains(" live-units\n"));
    key(&mut c, "Escape");
    assert!(c.modal.is_none(), "{}", c.status);
    end_round(&mut c);
    assert!(c.modal.is_none(), "{}", c.status);

    let (mut c, ..) = rail_loop_scene(&f, false);
    end_round(&mut c);
    assert!(!c.checkpoint().unwrap().contains("long-move"));
}

/// The first Philosophy: the Golden Age is told in the words of the player's `Game.txt`, or ours, then
/// the free advance is chosen in the usual box, and then the next project (#863).
#[test]
fn the_golden_age_of_philosophy_is_told_and_its_advance_chosen() {
    const PHILOSOPHY: usize = 60;
    for (installed, first) in [(true, true), (false, true), (true, false)] {
        let f = Fixture::new();
        if installed {
            let text = "@GOLDENAGE\n@width=320\n@title=Golden\nThinkers in the\n%STRING0 city of %STRING1!\n\n";
            fs::write(f.rules_root().join("Original/Game.txt"), text).unwrap();
        }
        // The authored rules end at advance 11.
        let path = f.rules_root().join("Rules.txt");
        let last = "Advance 11, 12, 0, nil, nil, 0, 1 ; T11\n";
        let more: String = (12..70)
            .map(|id| format!("Advance {id}, 1, 0, nil, nil, 0, 1 ; T{id}\n"))
            .collect();
        let rules = fs::read_to_string(&path).unwrap().replace("\r\n", "\n");
        assert!(rules.contains(last));
        fs::write(&path, rules.replace(last, &format!("{last}{more}"))).unwrap();
        let mut c = f.client();
        unlisted(&mut c);
        start(&mut c);
        founding(&mut c);
        let edit = |w: &mut engine::WorldState| {
            for known in &mut w.techs {
                known[PHILOSOPHY / 8] &= !(1 << (PHILOSOPHY % 8));
            }
            let human = w.human_mask.trailing_zeros() as usize;
            if !first {
                w.techs[7][PHILOSOPHY / 8] |= 1 << (PHILOSOPHY % 8);
            }
            w.research[human].target = PHILOSOPHY as i16;
            w.research[human].progress = 30000;
            // Trade, for a science in which the discovery is made.
            w.map.road.fill(true);
            w.map.improvements.iter_mut().for_each(|i| *i |= 0x10);
            w.cities[0].size = 6;
        };
        let session = &mut c.loaded.as_mut().unwrap().session;
        session.edit_world_for_tests(|w, _| edit(w));
        c.refresh();
        let known = |c: &Client| c.view().unwrap().observation.research.available.len();
        key(&mut c, "Ctrl+n");
        if matches!(c.modal, Some(Modal::Confirm { .. })) {
            key(&mut c, "Enter");
        }
        ready(&mut c);
        if !first {
            assert!(log_lines(&c).contains(&"Discovered Advance 60"));
            let research = matches!(c.modal, Some(Modal::Research));
            assert!(
                research,
                "no Golden Age for a second civ, only the next project"
            );
            continue;
        }
        let Some(Modal::Notice { title, lines }) = &c.modal else {
            panic!("the box opens: {} {:?}", c.status, c.notice_log)
        };
        assert_eq!(*title, news::GOLDEN_AGE_TITLE);
        let shown = lines.join(" ");
        let wanted = if installed {
            "Thinkers in the Civilization 1 city of Athena!"
        } else {
            "Philosophers gather in the Civilization 1 city of Athena. You learn another advance at once."
        };
        assert_eq!(shown, wanted);
        key(&mut c, "Enter");
        assert!(matches!(c.modal, Some(Modal::Research)), "the free advance");
        let before = known(&c);
        assert_eq!(c.view().unwrap().observation.research.free_advances, 1);
        research(&mut c);
        let view = c.view().unwrap();
        assert_eq!(view.observation.research.free_advances, 0);
        assert!(known(&c) < before, "learnt at once");
        assert!(matches!(c.modal, Some(Modal::Research)), "the next project");
        research(&mut c);
        assert!(c.view().unwrap().observation.research.target.is_some());
        // Then the city, which is in disorder.
        assert_eq!(news_box(&c), ["Athena is in disorder."]);
        key(&mut c, "Enter");
        assert!(c.modal.is_none(), "told once");
    }
}

/// The art folders of an installation that hold pictures of their own (#878), as the clients load them.
fn installed_art_folders(home: &Path) -> Vec<(String, Resources)> {
    let mut found = vec![(
        "Original".to_string(),
        Resources::load(home, "Original").unwrap(),
    )];
    for path in crate::resources::list_scenarios(home) {
        let folder = path.rsplit_once('/').map_or("", |(folder, _)| folder);
        if !path.to_ascii_lowercase().ends_with(".scn") || found.iter().any(|(f, _)| f == folder) {
            continue;
        }
        if let Ok((resources, _)) = Resources::load_scenario(home, &path) {
            found.push((folder.to_string(), resources));
        }
    }
    for folder in ["Fantasy", "Scifi"] {
        if let Ok(resources) = Resources::load(home, folder) {
            found.push((folder.to_string(), resources));
        }
    }
    found
}

/// Fourteen and fifteen terrains: every ground has its picture, the row after them is the roads', and none more is a ground.
#[test]
fn installed_sheets_of_twelve_to_fifteen_terrains_are_cut() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let league = "Scenario/League";
    for (path, grounds) in [
        (
            format!("{league}/The_Korean_War_Redux/KOREAN WAR ToTPP v1.scn"),
            14,
        ),
        (
            format!("{league}/The_Spanish_Civil_War_ToTPP/SPANISH CIVIL WAR v2 ToTPP.scn"),
            15,
        ),
    ] {
        if !Path::new(&home).join(&path).is_file() {
            continue;
        }
        let (resources, _) = Resources::load_scenario(Path::new(&home), &path).unwrap();
        assert_eq!(
            resources.rules.ground_names().len(),
            grounds as usize,
            "{path}"
        );
        let atlas = Atlas::load(&resources).unwrap();
        let ground = |t: &u32| atlas.sprites.contains_key(&format!("terrain-{t}-0"));
        assert_eq!((0..20).filter(ground).count() as u32, grounds, "{path}");
        let seen = |name: String| {
            let pixels = atlas.sprites[&name].rgba.as_chunks::<4>().0;
            pixels.iter().filter(|p| p[3] != 0).count()
        };
        // A ground fills its square, a road crosses it.
        assert!(
            (0..grounds).all(|t| seen(format!("terrain-{t}-0")) > 900),
            "{path}"
        );
        assert!(
            (1..9).all(|k| (1..700).contains(&seen(format!("road-{k}")))),
            "{path}"
        );
    }
}

/// The sheets of sixteen terrains (#886): every tile, river mouth and coast of Hannibal and Warring States is cut within
/// the sheet's green grid and has something on it, and the Rules' `@OVERLAYS` give a tall picture its height.
#[test]
fn installed_sheets_of_sixteen_terrains_are_cut_along_their_grid() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    for (path, tall, usual) in [
        ("Scenario/Hannibal/Hannibal.scn", 11, 3),
        ("Scenario/china/Warring States.scn", 5, 3),
    ] {
        if !Path::new(&home).join(path).is_file() {
            continue;
        }
        let (resources, _) = Resources::load_scenario(Path::new(&home), path).unwrap();
        let atlas = Atlas::load(&resources).unwrap();
        let ground = |t: u32| atlas.sprites.contains_key(&format!("terrain-{t}-0"));
        assert!((0..12).all(ground), "{path}");
        for (name, sprite) in &atlas.sprites {
            let prefix = name.split('-').next().unwrap();
            if ![
                "terrain", "overlay", "road", "rail", "river", "mouth", "coast",
            ]
            .contains(&prefix)
            {
                continue;
            }
            let line = |p: &&[u8; 4]| p[3] != 0 && p[1] > 230 && p[0] < 30 && p[2] < 30;
            let pixels = sprite.rgba.as_chunks::<4>().0;
            assert!(
                pixels.iter().filter(line).count() < 20,
                "{path}: {name} holds a grid line"
            );
            if ["river", "mouth", "coast"].contains(&prefix) {
                assert!(pixels.iter().any(|p| p[3] != 0), "{path}: {name} is empty");
            }
        }
        assert_eq!(
            atlas.overlay(tall, 15, 0),
            Some((format!("overlay-{tall}-15"), 48.))
        );
        assert_eq!(
            atlas.overlay(usual, 5, 0),
            Some((format!("overlay-{usual}-5"), 32.))
        );
        assert_eq!(atlas.overlay(10, 0, 0), None);
    }
}

/// Whether the pictures of this folder were looked at one by one, so that a pixel more is a fault of ours. A person's
/// installation can have scenarios from anywhere, whose authors paint inside of a cell what colour they like; those are
/// only reported.
fn art_is_known(folder: &str) -> bool {
    let folder = folder.trim_end_matches("/SCN");
    let known = [
        "Original",
        "Fantasy",
        "Scifi",
        "Midgard",
        "FallRome",
        "Scenario/FallRome",
        "Scenario/Hannibal",
        "Scenario/china",
        "Scenario/Roman Civil Wars",
        "Scenario/ToT_AE-1200BC",
        "Scenario/ToT_Constantine",
        "Scenario/Caesar",
    ];
    known.contains(&folder) || folder.starts_with("Scenario/League/")
}

/// Every improvement and wonder has its own picture (#885): no cell of the installation's sheets is empty or
/// cut across the magenta grid, and in the original's no two are the same.
#[test]
fn installed_wonders_have_their_own_pictures() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    for (folder, resources) in &installed_art_folders(Path::new(&home)) {
        let atlas = Atlas::load(resources).unwrap();
        let picture = |id: u32| &atlas.sprites[&format!("improvement-{id}")].rgba;
        for id in 40..68 {
            let pixels = picture(id).as_chunks::<4>().0;
            let magenta = |p: &&[u8; 4]| p[0] > 240 && p[1] < 12 && p[2] > 240;
            let grid = pixels.iter().filter(magenta).count();
            if grid >= 36 {
                println!("{folder}: wonder {id} has {grid} pixels of the grid's colour");
            }
            assert!(
                grid < 36 || !art_is_known(folder),
                "{folder}: wonder {id} has {grid} pixels of the grid"
            );
            if folder == "Original" {
                assert!((1..id).all(|other| picture(other) != picture(id)), "{id}");
            }
        }
    }
}

#[test]
fn installed_art_shows_no_background_colour() {
    let Ok(home) = std::env::var("CIVTOT_HOME") else {
        return;
    };
    let folders = installed_art_folders(Path::new(&home));
    assert!(folders.len() >= 8, "only {}", folders.len());
    let mut shown = Vec::new();
    // A script can put other sheets on the ground, summer's and winter's: they are cut like the scenario's own.
    let mut looks: Vec<(String, Atlas)> = Vec::new();
    for (folder, resources) in &folders {
        looks.push((folder.clone(), Atlas::load(resources).unwrap()));
        for (name, first) in &resources.told_pictures {
            let other = name.replace("terrain1", "terrain2");
            let second = resources.told_pictures.get(&other);
            if let Some(second) = second.filter(|_| other != *name) {
                let mut here = resources.for_map(0);
                here.sheets.insert("terrain1".into(), first.clone());
                here.sheets.insert("terrain2".into(), second.clone());
                looks.push((format!("{folder}: {name}"), Atlas::load(&here).unwrap()));
            }
        }
    }
    for (look, atlas) in &looks {
        let folder = look.split(": ").next().unwrap_or(look);
        // Opaque pixels, in the original's 15-bit colour, of magenta, the background purple
        // and the background grey of the sheets.
        let mut count = [0usize; 3];
        let mut whose: Vec<String> = Vec::new();
        for (name, sprite) in &atlas.sprites {
            // The stone of the panels and the improvement pictures are drawn whole.
            if matches!(name.as_str(), "chrome" | "panel" | "band" | "panel-mid")
                || name.starts_with("improvement-")
                // Whole sheets as a script names them; what it takes for the ground is cut, above.
                || name.starts_with("told-")
            {
                continue;
            }
            let before = count;
            for p in sprite.rgba.as_chunks::<4>().0 {
                if p[3] == 0 {
                    continue;
                }
                match engine::palette::rgb555(p[0], p[1], p[2]) {
                    engine::palette::MAGENTA => count[0] += 1,
                    engine::palette::UNIT_PURPLE => count[1] += 1,
                    0x4210 => count[2] += 1,
                    _ => {}
                }
            }
            let (magenta, purple) = (count[0] - before[0], count[1] - before[1]);
            if magenta + purple > 0 {
                whose.push(format!("{name} ({magenta} magenta, {purple} purple)"));
            }
        }
        println!(
            "{look}: magenta {} purple {} grey {}",
            count[0], count[1], count[2]
        );
        // Grey is also a colour of the pictures themselves, so it is only reported. The purple left
        // is paint of the sheet inside a picture whose corner is magenta, which the original draws
        // too: a railroad hub's corners and the "GB" signature (FallRome), coast pieces cut from a
        // sheet laid out for ToTPP (china), specks of city pictures, walled or not (the other two) and one pixel.
        // The files in SCN are shown with FallRome's own pictures.
        let painted = match folder.trim_end_matches("/SCN") {
            "FallRome" | "Scenario/FallRome" => 1053,
            "Scenario/china" => 1118,
            // Two of them in the frame of an advance's icon.
            "Scenario/Roman Civil Wars" => 69,
            "Scenario/ToT_AE-1200BC" => 109,
            // One in a face, which is cut twice, and two in an advance's icon.
            "Scifi" => 4,
            // Specks in the support arrows and in a painted portrait.
            "Scenario/Caesar" => 3,
            f if f.ends_with("/Germanicus_on_the_Rhine") => 2,
            _ => 0,
        };
        if count[0] > 0 || count[1] > painted {
            println!("{look}: {}", whose.join(", "));
            if art_is_known(folder) {
                shown.push(format!("{look}: {count:?} in {}", whose.join(", ")));
            }
        }
    }
    assert!(shown.is_empty(), "{shown:#?}");
}
