//! What lies on the squares of the map, in the original's order ([`ground`]).
use super::*;
use crate::client::ground::Ground;

const HANNIBAL: &str = "Scenario/Hannibal/Hannibal.scn";

fn scenario(saves: &Path, path: &str) -> Option<Client> {
    let home = std::env::var("CIVTOT_HOME").ok()?;
    if !Path::new(&home).join(path).is_file() {
        return None;
    }
    let mut c = seeded_client(home, saves.join("saves"));
    c.pick_scenario(path).unwrap();
    button(&mut c, "Play alone");
    while c.modal.is_some() {
        c.modal = None;
    }
    Some(c)
}

fn known(v: &HumanView) -> Vec<(usize, u16, u16, engine::player::TileView)> {
    let half = usize::from(v.observation.w2) / 2;
    let place = |(i, t): (usize, &Option<engine::player::TileView>)| {
        let y = (i / half) as u16;
        Some((i, ((i % half) * 2) as u16 + (y & 1), y, (*t)?))
    };
    v.observation
        .seen
        .iter()
        .enumerate()
        .filter_map(place)
        .collect()
}

/// The pictures of one square, painted alone.
fn painted(c: &Client, v: &HumanView, at: (usize, u16, u16), zoom: f64, bare: bool) -> Vec<String> {
    let ground = Ground::of(c, v, (zoom, zoom), bare, false);
    let mut draws = Vec::new();
    c.tile_draw(&mut draws, &ground, at, (100., 100.));
    let names = draws.into_iter().filter_map(|d| match d {
        Draw::Sprite { sprite, .. } => Some(sprite),
        _ => None,
    });
    names.collect()
}

fn kind(name: &str) -> &str {
    name.split(['-', '~']).next().unwrap()
}

#[test]
fn resources_shields_and_villages_lie_where_the_yields_have_them() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(c) = scenario(scratch.path(), HANNIBAL) else {
        return;
    };
    let v = c.view().unwrap().clone();
    let l = c.loaded.as_ref().unwrap();
    let save = tot_kit::parse_sav(l.scenario_snapshot.as_ref().unwrap()).unwrap();
    let seed = save.map_header.raw[4] as u16;
    let (mut resources, mut shields) = (0, 0);
    for (i, x, y, tile) in known(&v) {
        let byte = tile.terrain | if tile.special { 0x40 } else { 0 };
        let (tx, ty) = (i32::from(x), i32::from(y));
        let want = engine::yields::special(seed, byte, tx, ty);
        let names = painted(&c, &v, (i, x, y), 1., false);
        let special = names.iter().find(|n| kind(n) == "special");
        let name = (want > 0).then(|| format!("special-{}-{want}", tile.terrain));
        assert_eq!(special, name.as_ref(), "{x}, {y}");
        let shield = tile.terrain == 2 && engine::yields::grassland_shield(tx, ty);
        assert_eq!(names.iter().any(|n| n == "shield"), shield, "{x}, {y}");
        resources += usize::from(want > 0);
        shields += usize::from(shield);
        // The bare land keeps both, a small map neither.
        let bare: Vec<_> = painted(&c, &v, (i, x, y), 1., true);
        assert_eq!(bare.iter().any(|n| kind(n) == "special"), want > 0);
        assert_eq!(bare.iter().any(|n| n == "shield"), shield, "{x}, {y}");
        assert!(!bare.iter().any(|n| matches!(kind(n), "road" | "village")));
        let small = painted(&c, &v, (i, x, y), 1. - 4. * ZOOM_STEP, false);
        assert!(!small
            .iter()
            .any(|n| matches!(kind(n), "special" | "shield")));
    }
    assert!(resources > 20 && shields > 20, "{resources} {shields}");
    // Every picture is there.
    let atlas = c.atlas().unwrap();
    for id in (0..16).filter(|id| *id != 2) {
        let has = |n| atlas.sprites.contains_key(&format!("special-{id}-{n}"));
        let ground = atlas.sprites.contains_key(&format!("terrain-{id}-0"));
        assert!(!ground || has(1) && has(2), "{id}");
    }
}

/// The order of the original's painter, with everything on one square.
#[test]
fn the_layers_come_in_the_originals_order() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(c) = scenario(scratch.path(), HANNIBAL) else {
        return;
    };
    let mut v = c.view().unwrap().clone();
    let all = known(&v);
    let (i, x, y, _) = *(all.iter())
        .find(|(_, x, y, t)| c.find_at((*x, *y)).resource > 0 && t.terrain != 10)
        .unwrap();
    let order = |v: &HumanView| {
        let names = painted(&c, v, (i, x, y), 1., false);
        let mut kinds: Vec<_> = names.iter().map(|n| kind(n).to_string()).collect();
        kinds.dedup();
        kinds
    };
    v.observation.cities.clear();
    {
        let tile = v.observation.seen[i].as_mut().unwrap();
        (tile.river, tile.road, tile.rail) = (true, true, false);
    }
    v.observation.improvements[i] = 0x04 | 0x10 | 0x80;
    let with = |kinds: Vec<String>| -> Vec<String> {
        let what = [
            "river",
            "irrigation",
            "special",
            "road",
            "mine",
            "pollution",
            "fortress",
        ];
        kinds
            .into_iter()
            .filter(|k| what.contains(&k.as_str()))
            .collect()
    };
    let want = ["river", "irrigation", "special", "road", "pollution"];
    assert_eq!(with(order(&v)), want);
    // A mine lies over the road, a fortress over the pollution.
    v.observation.improvements[i] = 0x08 | 0x10 | 0x80 | 0x40;
    let want = ["river", "special", "road", "mine", "pollution", "fortress"];
    let got = with(order(&v));
    assert_eq!(got[..5], want[..5]);
}

#[test]
fn a_square_says_what_lies_on_it() {
    let scratch = tempfile::tempdir().unwrap();
    let Some(c) = scenario(scratch.path(), HANNIBAL) else {
        return;
    };
    let v = c.view().unwrap().clone();
    let rules = c.rules_here().unwrap();
    let rows = &rules.section("TERRAIN").unwrap().rows;
    let mut seen = 0;
    for (_, x, y, tile) in known(&v) {
        let find = c.find_at((x, y));
        let words = c.ground_words(tile.terrain, (x, y));
        let row = usize::from(tile.terrain) + 11 * usize::from(find.resource);
        if find.resource > 0 && rules.ground_names().len() == 11 {
            assert!(words.contains(rows[row][0].trim()), "{words}");
            seen += 1;
        }
        assert_eq!(words.ends_with("village"), find.village, "{words}");
    }
    assert!(seen > 20 || rules.ground_names().len() != 11);
}

/// What nobody has seen is not told, and nothing of this is in a saved game.
#[test]
fn the_unknown_is_not_told() {
    let f = Fixture::new();
    let mut c = f.client();
    start(&mut c);
    c.modal = None;
    let before = c.checkpoint();
    let v = c.view().unwrap().clone();
    let half = usize::from(v.observation.w2) / 2;
    let mut hidden = 0;
    for (i, tile) in v.observation.seen.iter().enumerate() {
        let y = (i / half) as u16;
        let x = ((i % half) * 2) as u16 + (y & 1);
        if tile.is_none() {
            assert_eq!(c.find_at((x, y)), engine::human::Find::default());
            hidden += 1;
        }
    }
    assert!(hidden > 100);
    assert_eq!(c.checkpoint(), before);
}

/// Midgard's transporters have pictures on both their maps, and its villages stand.
#[test]
fn transporters_and_villages_of_a_game_on_four_maps() {
    let scratch = tempfile::tempdir().unwrap();
    let home = std::env::var("CIVTOT_HOME").unwrap_or_default();
    if !Path::new(&home).join("Midgard/Midgard.SCN").is_file() {
        return;
    }
    let mut c = seeded_client(home, scratch.path().join("saves"));
    c.pick_scenario("Midgard/Midgard.SCN").unwrap();
    c.action(Action::WatchScenario).unwrap();
    let mut found = [(0, 0); 4];
    for (map, found) in found.iter_mut().enumerate() {
        c.show_map(map);
        let v = c.whole_view().unwrap();
        for (i, x, y, _) in known(&v) {
            // On the bare land stands nothing.
            let bare = painted(&c, &v, (i, x, y), 1., true);
            assert!(!(bare.iter()).any(|n| matches!(kind(n), "village" | "transporter")));
            for name in painted(&c, &v, (i, x, y), 1., false) {
                found.0 += usize::from(kind(&name) == "transporter");
                found.1 += usize::from(kind(&name) == "village");
                let there = kind(&name) == "special" || c.picture(&name).is_some();
                assert!(there, "map {map}: {name}");
            }
        }
    }
    let transporters: usize = found.iter().map(|f| f.0).sum();
    assert!(transporters >= 22, "{found:?}");
    assert!(found[0].1 > 20, "{found:?}");
}
